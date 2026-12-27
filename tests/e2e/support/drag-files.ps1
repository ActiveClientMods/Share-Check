<#
Drags files onto the window of a program with the real mouse, as a person does from Explorer.
It opens a small window that offers the files, presses the mouse on it, moves to the middle of
the target and lets go. Afterwards the mouse is back where it was.

Needs Windows PowerShell 5.1, which has the desktop libraries built in.
#>
param(
  # The path of the program whose window gets the files.
  [Parameter(Mandatory)] [string] $Program,
  # The full paths of the files, separated by "|".
  [Parameter(Mandatory)] [string] $Files
)
$ErrorActionPreference = "Stop"

Add-Type -ReferencedAssemblies System.Windows.Forms, System.Drawing @"
using System;
using System.Collections.Specialized;
using System.Drawing;
using System.Runtime.InteropServices;
using System.Threading;
using System.Windows.Forms;

/// <summary>A small window that offers files and drags them to another window by itself.</summary>
public sealed class DragSource : Form {
  [StructLayout(LayoutKind.Sequential)] struct Box { public int Left, Top, Right, Bottom; }
  [DllImport("user32.dll")] static extern bool GetWindowRect(IntPtr window, out Box box);
  [DllImport("user32.dll")] static extern bool SetWindowPos(IntPtr window, IntPtr after, int x, int y, int w, int h, uint flags);
  [DllImport("user32.dll")] static extern void mouse_event(uint flags, uint x, uint y, uint data, UIntPtr extra);
  [DllImport("user32.dll")] public static extern bool SetProcessDPIAware();
  const uint MoveFlag = 1, LeftDownFlag = 2, LeftUpFlag = 4, KeepSizeAndPlace = 0x13;
  static readonly IntPtr InFront = new IntPtr(-1), NotInFront = new IntPtr(-2);

  readonly IntPtr target;
  readonly StringCollection files = new StringCollection();

  /// <summary>What the target did with the files. None means it refused them.</summary>
  public DragDropEffects Effect = DragDropEffects.None;
  /// <summary>Whether the mouse was pressed on this window.</summary>
  public bool Started;

  public DragSource(IntPtr target, string[] paths) {
    this.target = target;
    files.AddRange(paths);
    FormBorderStyle = FormBorderStyle.None;
    ShowInTaskbar = false;
    TopMost = true;
    StartPosition = FormStartPosition.Manual;
    Bounds = new Rectangle(0, 0, 80, 80);
    BackColor = Color.SteelBlue;
  }

  protected override void OnMouseDown(MouseEventArgs e) {
    Started = true;
    var data = new DataObject();
    data.SetFileDropList(files);
    Effect = DoDragDrop(data, DragDropEffects.Copy);
    Close();
  }

  protected override void OnShown(EventArgs e) {
    base.OnShown(e);
    Point start = PointToScreen(new Point(40, 40));
    IntPtr source = Handle;
    // DoDragDrop blocks this thread until the mouse is let go, so another one moves it
    var mouse = new Thread(() => Drag(source, start));
    mouse.IsBackground = true;
    mouse.Start();
  }

  void Drag(IntPtr source, Point start) {
    Point before = Cursor.Position;
    SetWindowPos(target, InFront, 0, 0, 0, 0, KeepSizeAndPlace);
    // On a small screen the target can lie over this window, and would get the click
    SetWindowPos(source, InFront, 0, 0, 0, 0, KeepSizeAndPlace);
    Box box;
    GetWindowRect(target, out box);
    var end = new Point((box.Left + box.Right) / 2, (box.Top + box.Bottom) / 2);
    Cursor.Position = start;
    Thread.Sleep(100);
    mouse_event(LeftDownFlag, 0, 0, 0, UIntPtr.Zero);
    Thread.Sleep(150);
    const int steps = 12;
    for (int i = 1; i <= steps; i++) {
      Cursor.Position = new Point(start.X + (end.X - start.X) * i / steps, start.Y + (end.Y - start.Y) * i / steps);
      mouse_event(MoveFlag, 0, 0, 0, UIntPtr.Zero);
      Thread.Sleep(20);
    }
    Thread.Sleep(150);
    mouse_event(LeftUpFlag, 0, 0, 0, UIntPtr.Zero);
    Thread.Sleep(100);
    SetWindowPos(target, NotInFront, 0, 0, 0, 0, KeepSizeAndPlace);
    Cursor.Position = before;
    // Closes the window when the mouse never reached it
    Thread.Sleep(3000);
    if (IsHandleCreated) BeginInvoke(new Action(Close));
  }
}
"@

[void][DragSource]::SetProcessDPIAware()
$running = @(Get-Process | Where-Object { $_.Path -eq $Program -and $_.MainWindowHandle -ne 0 })
if ($running.Count -ne 1) { throw "Expected one window of $Program but found $($running.Count)" }
$source = New-Object DragSource($running[0].MainWindowHandle, $Files.Split("|"))
[Windows.Forms.Application]::Run($source)
if (!$source.Started) { throw "The mouse did not reach the window that offers the files" }
if ($source.Effect -eq "None") { throw "The window did not take the files" }
