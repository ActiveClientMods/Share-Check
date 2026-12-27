<#
Clicks into the window of a program with the real mouse, and presses a key of the real keyboard
afterwards when one is named. The driver of the tests only simulates both inside the page, so it
can't show what the browser around the page would do. Afterwards the mouse is back where it was.
#>
param(
  # The path of the program whose window is clicked.
  [Parameter(Mandatory)] [string] $Program,
  # The distance from the left edge of the page, in pixels of the screen.
  [Parameter(Mandatory)] [int] $Left,
  # The distance from the upper edge of the page, in pixels of the screen.
  [Parameter(Mandatory)] [int] $Top,
  # The button of the mouse.
  [Parameter(Mandatory)] [ValidateSet("left", "right")] [string] $Button,
  # The name of a key, such as F5, as in System.Windows.Forms.Keys.
  [string] $Key
)
$ErrorActionPreference = "Stop"

Add-Type -AssemblyName System.Windows.Forms, System.Drawing
Add-Type -Namespace Real -Name Input -MemberDefinition @"
[StructLayout(LayoutKind.Sequential)] public struct Place { public int X, Y; }
[DllImport("user32.dll")] public static extern bool SetProcessDPIAware();
[DllImport("user32.dll")] public static extern bool ClientToScreen(IntPtr window, ref Place place);
[DllImport("user32.dll")] public static extern IntPtr GetForegroundWindow();
[DllImport("user32.dll")] public static extern bool SetWindowPos(IntPtr window, IntPtr after, int x, int y, int w, int h, uint flags);
[DllImport("user32.dll")] public static extern void mouse_event(uint flags, uint x, uint y, uint data, UIntPtr extra);
[DllImport("user32.dll")] public static extern void keybd_event(byte key, byte scan, uint flags, UIntPtr extra);
"@
$keepSizeAndPlace = 0x13
$inFront = [IntPtr] -1
$notInFront = [IntPtr] -2
$keyUp = 2
$press, $release = if ($Button -eq "right") { 8, 16 } else { 2, 4 }

[void][Real.Input]::SetProcessDPIAware()
$running = @(Get-Process | Where-Object { $_.Path -eq $Program -and $_.MainWindowHandle -ne 0 })
if ($running.Count -ne 1) { throw "Expected one window of $Program but found $($running.Count)" }
$window = $running[0].MainWindowHandle

$place = New-Object Real.Input+Place
$place.X = $Left
$place.Y = $Top
[void][Real.Input]::ClientToScreen($window, [ref] $place)
$before = [Windows.Forms.Cursor]::Position
[void][Real.Input]::SetWindowPos($window, $inFront, 0, 0, 0, 0, $keepSizeAndPlace)
try {
  [Windows.Forms.Cursor]::Position = New-Object Drawing.Point($place.X, $place.Y)
  Start-Sleep -Milliseconds 100
  [Real.Input]::mouse_event($press, 0, 0, 0, [UIntPtr]::Zero)
  Start-Sleep -Milliseconds 50
  [Real.Input]::mouse_event($release, 0, 0, 0, [UIntPtr]::Zero)
  Start-Sleep -Milliseconds 200
  # A key goes to the window in front, which must not be one of the user
  if ([Real.Input]::GetForegroundWindow() -ne $window) { throw "The click did not bring the window to the front" }
  if ($Key) {
    $code = [byte] [Windows.Forms.Keys]::$Key
    [Real.Input]::keybd_event($code, 0, 0, [UIntPtr]::Zero)
    [Real.Input]::keybd_event($code, 0, $keyUp, [UIntPtr]::Zero)
  }
} finally {
  [void][Real.Input]::SetWindowPos($window, $notInFront, 0, 0, 0, 0, $keepSizeAndPlace)
  [Windows.Forms.Cursor]::Position = $before
}
