# Tests the finished installer as a person would use it. It installs the app, runs the entry in the
# Explorer menu, reads the result from the window, and uninstalls the app again.
#
# The published app has no test driver in it, so the window is read like a screen reader does.
param(
    # The installer to test
    [Parameter(Mandatory)] [string] $Installer,
    # The entry is run for all PDF files in this folder at once
    [Parameter(Mandatory)] [string] $Folder,
    # One of these files, and text that the window has to show for it
    [Parameter(Mandatory)] [string] $File,
    [Parameter(Mandatory)] [string] $ExpectedText,
    # How long to wait for each step
    [int] $TimeoutSeconds = 60
)

$ErrorActionPreference = 'Stop'
Add-Type -AssemblyName UIAutomationClient, UIAutomationTypes

$installFolder = Join-Path $env:LOCALAPPDATA 'Share Check'
$program = Join-Path $installFolder 'share-check.exe'
$menuEntry = 'HKCU:\Software\Classes\SystemFileAssociations\.pdf\shell\ShareCheck'

# Waits until a condition is true and returns its value
function Wait-Until([string] $What, [scriptblock] $Condition) {
    $end = (Get-Date).AddSeconds($TimeoutSeconds)
    while ((Get-Date) -lt $end) {
        $value = & $Condition
        if ($value) { return $value }
        Start-Sleep -Milliseconds 250
    }
    throw "Waited $TimeoutSeconds seconds, but $What."
}

# Returns the running processes of the installed app
function Get-App { Get-Process -Name 'share-check' -ErrorAction Ignore | Where-Object Path -EQ $program }

# Returns the main window. The app also has a hidden window with another title, which gets files from later starts
function Get-AppWindow {
    $title = [Windows.Automation.PropertyCondition]::new([Windows.Automation.AutomationElement]::NameProperty, 'Share Check')
    $windows = [Windows.Automation.AutomationElement]::RootElement.FindAll([Windows.Automation.TreeScope]::Children, $title)
    $windows | Where-Object { $_.Current.ProcessId -in @(Get-App).Id } | Select-Object -First 1
}

# Returns the names of all elements in a window
function Get-WindowText([Windows.Automation.AutomationElement] $Window) {
    $all = [Windows.Automation.Condition]::TrueCondition
    $Window.FindAll([Windows.Automation.TreeScope]::Descendants, $all) | ForEach-Object { $_.Current.Name }
}

# Returns the row of a file in the list, once it is there
function Get-FileRow([Windows.Automation.AutomationElement] $Window, [string] $Name) {
    $isButton = [Windows.Automation.PropertyCondition]::new([Windows.Automation.AutomationElement]::ControlTypeProperty, [Windows.Automation.ControlType]::Button)
    $Window.FindAll([Windows.Automation.TreeScope]::Descendants, $isButton) | Where-Object { $_.Current.Name.StartsWith($Name) } | Select-Object -First 1
}

if (Test-Path $installFolder) { throw 'Share Check is already installed here. Uninstall it before this test.' }

$setup = Start-Process -FilePath $Installer -ArgumentList '/S' -Wait -PassThru
if ($setup.ExitCode -ne 0) { throw "The installer ended with code $($setup.ExitCode)." }
if (-not (Test-Path $program)) { throw 'The installer did not install the app.' }
if (-not (Select-String -Quiet 'hayro' (Join-Path $installFolder 'licenses.txt'))) { throw 'The licences of the libraries are missing.' }
Write-Output "Installed. The menu entry reads: $((Get-ItemProperty $menuEntry).MUIVerb)"

try {
    $files = (New-Object -ComObject Shell.Application).NameSpace((Resolve-Path $Folder).Path).Items()
    $files.Filter(0x40, '*.pdf') # 0x40 leaves out folders
    $start = Get-Date
    $files.InvokeVerbEx('ShareCheck')

    $window = Wait-Until 'the app did not open' { Get-AppWindow }
    $expected = @($files | ForEach-Object { [IO.Path]::GetFileName($_.Path) })
    $missing = $expected
    try {
        Wait-Until 'the window did not show everything' {
            $shown = @(Get-WindowText $window)
            $script:missing = @($expected | Where-Object { -not ($shown -match [regex]::Escape($_)) })
            $script:missing.Count -eq 0
        } | Out-Null
    }
    catch { throw "$_ Missing: $($missing -join ', ')" }
    $seconds = [math]::Round(((Get-Date) - $start).TotalSeconds, 1)
    Write-Output "The window shows $($files.Count) files after $seconds seconds"

    $row = Wait-Until "the list has no row for $File" { Get-FileRow $window $File }
    $row.GetCurrentPattern([Windows.Automation.InvokePattern]::Pattern).Invoke()
    Wait-Until "the window did not show the text '$ExpectedText'" { (Get-WindowText $window) -contains $ExpectedText } | Out-Null

    Wait-Until 'more than one app stayed open' { @(Get-App).Count -eq 1 } | Out-Null
}
finally {
    Get-App | Stop-Process
    Wait-Until 'the app did not end' { -not (Get-App) } | Out-Null
    Start-Process -FilePath (Join-Path $installFolder 'uninstall.exe') -ArgumentList '/S' -Wait
}

Wait-Until 'the uninstaller left the folder of the app' { -not (Test-Path $installFolder) } | Out-Null
if (Test-Path $menuEntry) { throw 'The uninstaller left the entry in the Explorer menu.' }
Write-Output 'Uninstalled. Nothing is left in the folder of the app or the Explorer menu'
