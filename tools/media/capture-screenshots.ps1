<#
.SYNOPSIS
Takes the screenshots in docs/media from a demo history, on Windows.

.DESCRIPTION
Builds a debug Magpie with its own identifier (app.magpie.demo), so it keeps
its data apart from a real Magpie, fills its history from demo-history.json
and captures the windows. The artificial intelligence shots need its models in
the demo's local data folder (download them once by turning it on in a demo
run); without them those shots are skipped. Popups and the settings window are captured on
their own with PrintWindow, so nothing else on the screen can show up in
them; the widget scene is taken over a plain backdrop window.

Quit Magpie before running it: both would want the same global shortcut.

.EXAMPLE
powershell -ExecutionPolicy Bypass -File tools/media/capture-screenshots.ps1
#>
#Requires -Version 5.1
$ErrorActionPreference = 'Stop'
Set-StrictMode -Version Latest

$Repo = (Resolve-Path (Join-Path $PSScriptRoot '..\..')).Path
$Media = Join-Path $Repo 'docs\media'
$Manifest = Join-Path $PSScriptRoot 'demo-history.json'
$DemoConfig = Join-Path $PSScriptRoot 'demo.tauri.conf.json'
$DataDir = Join-Path $env:APPDATA 'app.magpie.demo'
$IconsDir = Join-Path $env:TEMP 'magpie-demo-icons'
$FilesDir = Join-Path $env:PUBLIC 'Documents\Launch kit'
$Exe = Join-Path $Repo 'target\debug\magpie-desktop.exe'
# The models stay between runs: they take gigabytes to download.
$ModelsDir = Join-Path $env:LOCALAPPDATA 'app.magpie.demo\models'
# How long the demo history takes to index once the models are open.
$IndexingSeconds = 150

# Where each demo source may be installed, to borrow its real icon.
$Installed = @{
  code     = @("$env:LOCALAPPDATA\Programs\Microsoft VS Code\Code.exe", "$env:ProgramFiles\Microsoft VS Code\Code.exe")
  edge     = @("${env:ProgramFiles(x86)}\Microsoft\Edge\Application\msedge.exe", "$env:ProgramFiles\Microsoft\Edge\Application\msedge.exe")
  explorer = @("$env:windir\explorer.exe")
  notepad  = @("$env:windir\System32\notepad.exe")
  notion   = @("$env:LOCALAPPDATA\Programs\Notion\Notion.exe")
}

# Windows 11 rounds window corners by 8 logical pixels.
$CornerRadius = 8
# Room around the widget scene, in logical pixels.
$SceneMargin = 40
# The backdrop of the widget scene: the cream of the brand.
$BackdropColor = '#ECE7DC'
# How long windows get to appear or repaint, in milliseconds.
$Settle = 1200

Add-Type -AssemblyName System.Drawing, System.Windows.Forms, UIAutomationClient, UIAutomationTypes
Add-Type -ReferencedAssemblies System.Drawing @'
using System;
using System.Drawing;
using System.Drawing.Drawing2D;
using System.Drawing.Imaging;
using System.Runtime.InteropServices;

public static class MagpieShot {
  [StructLayout(LayoutKind.Sequential)] public struct RECT { public int Left, Top, Right, Bottom; }

  [DllImport("user32.dll")] public static extern bool SetProcessDPIAware();
  [DllImport("user32.dll")] public static extern IntPtr GetForegroundWindow();
  [DllImport("user32.dll")] public static extern bool SetForegroundWindow(IntPtr window);
  [DllImport("user32.dll")] public static extern bool GetWindowRect(IntPtr window, out RECT rect);
  [DllImport("user32.dll")] public static extern uint GetWindowThreadProcessId(IntPtr window, out uint process);
  [DllImport("user32.dll")] public static extern bool PrintWindow(IntPtr window, IntPtr dc, uint flags);
  [DllImport("user32.dll")] public static extern bool SetCursorPos(int x, int y);
  [DllImport("user32.dll")] public static extern void mouse_event(uint flags, uint x, uint y, uint data, UIntPtr extra);
  [DllImport("user32.dll")] public static extern bool PostMessage(IntPtr window, uint message, IntPtr w, IntPtr l);
  [DllImport("user32.dll")] public static extern uint GetDpiForWindow(IntPtr window);
  [DllImport("dwmapi.dll")] static extern int DwmGetWindowAttribute(IntPtr window, int attribute, out RECT value, int size);

  const uint PW_RENDERFULLCONTENT = 2;
  const int DWMWA_EXTENDED_FRAME_BOUNDS = 9;
  const uint MOUSEEVENTF_LEFTDOWN = 2, MOUSEEVENTF_LEFTUP = 4;
  const uint WM_CLOSE = 0x10;

  /// The window as people see it, without the invisible resize borders.
  public static RECT VisibleBounds(IntPtr window) {
    RECT bounds;
    if (DwmGetWindowAttribute(window, DWMWA_EXTENDED_FRAME_BOUNDS, out bounds, Marshal.SizeOf(typeof(RECT))) != 0) {
      GetWindowRect(window, out bounds);
    }
    return bounds;
  }

  /// Renders one window by itself, cropped to what is visible and with the
  /// rounded corners Windows 11 draws.
  public static Bitmap Capture(IntPtr window, int cornerRadius) {
    RECT outer; GetWindowRect(window, out outer);
    RECT visible = VisibleBounds(window);
    using (var full = new Bitmap(outer.Right - outer.Left, outer.Bottom - outer.Top, PixelFormat.Format32bppArgb)) {
      using (var g = Graphics.FromImage(full)) {
        IntPtr dc = g.GetHdc();
        PrintWindow(window, dc, PW_RENDERFULLCONTENT);
        g.ReleaseHdc(dc);
      }
      var area = new Rectangle(visible.Left - outer.Left, visible.Top - outer.Top, visible.Right - visible.Left, visible.Bottom - visible.Top);
      var shot = new Bitmap(area.Width, area.Height, PixelFormat.Format32bppArgb);
      using (var g = Graphics.FromImage(shot))
      using (var path = RoundedRectangle(new Rectangle(0, 0, area.Width, area.Height), cornerRadius * (int)GetDpiForWindow(window) / 96)) {
        g.SmoothingMode = SmoothingMode.AntiAlias;
        using (var brush = new TextureBrush(full, area)) { g.FillPath(brush, path); }
      }
      return shot;
    }
  }

  /// Copies a part of the screen, for scenes made of several windows.
  public static Bitmap CaptureScreen(Rectangle area) {
    var shot = new Bitmap(area.Width, area.Height, PixelFormat.Format32bppArgb);
    using (var g = Graphics.FromImage(shot)) { g.CopyFromScreen(area.Location, Point.Empty, area.Size); }
    return shot;
  }

  public static void Click(int x, int y) {
    SetCursorPos(x, y);
    System.Threading.Thread.Sleep(150);
    mouse_event(MOUSEEVENTF_LEFTDOWN, 0, 0, 0, UIntPtr.Zero);
    System.Threading.Thread.Sleep(60);
    mouse_event(MOUSEEVENTF_LEFTUP, 0, 0, 0, UIntPtr.Zero);
  }

  public static void Close(IntPtr window) { PostMessage(window, WM_CLOSE, IntPtr.Zero, IntPtr.Zero); }

  public static uint ProcessOf(IntPtr window) { uint process; GetWindowThreadProcessId(window, out process); return process; }

  static GraphicsPath RoundedRectangle(Rectangle r, int radius) {
    int d = radius * 2;
    var path = new GraphicsPath();
    path.AddArc(r.Left, r.Top, d, d, 180, 90);
    path.AddArc(r.Right - d, r.Top, d, d, 270, 90);
    path.AddArc(r.Right - d, r.Bottom - d, d, d, 0, 90);
    path.AddArc(r.Left, r.Bottom - d, d, d, 90, 90);
    path.CloseFigure();
    return path;
  }
}
'@
[MagpieShot]::SetProcessDPIAware() | Out-Null
$Automation = [System.Windows.Automation.AutomationElement]

function Assert-MagpieClosed {
  if (Get-Process magpie-desktop -ErrorAction SilentlyContinue) {
    throw 'Magpie is running. Quit it first: the demo needs its global shortcut.'
  }
}

function Initialize-DemoData {
  foreach ($dir in $DataDir, $IconsDir, $FilesDir) {
    if (Test-Path $dir) { Remove-Item $dir -Recurse -Force }
  }
  New-Item -ItemType Directory $DataDir, $IconsDir, $FilesDir | Out-Null

  foreach ($source in $Installed.Keys) {
    $exe = $Installed[$source] | Where-Object { Test-Path $_ } | Select-Object -First 1
    if (-not $exe) { Write-Warning "No $source on this machine; its clips show without an icon."; continue }
    $icon = [System.Drawing.Icon]::ExtractAssociatedIcon($exe)
    $icon.ToBitmap().Save((Join-Path $IconsDir "$source.png"), [System.Drawing.Imaging.ImageFormat]::Png)
    $icon.Dispose()
  }

  Copy-Item (Join-Path $Repo 'brand\icon.png') (Join-Path $FilesDir 'magpie-icon.png')
  Set-Content (Join-Path $FilesDir 'launch-notes.md') "# Launch notes`n`nRecord the demo, write the release notes, ship." -Encoding UTF8
  Compress-Archive (Join-Path $FilesDir 'magpie-icon.png') (Join-Path $FilesDir 'screenshots.zip')
}

function Invoke-Native([string]$Description, [scriptblock]$Command) {
  Write-Host $Description
  & $Command
  if ($LASTEXITCODE -ne 0) { throw "$Description failed (exit code $LASTEXITCODE)." }
}

function Wait-Until([string]$What, [scriptblock]$Condition, [int]$Seconds = 60) {
  $deadline = (Get-Date).AddSeconds($Seconds)
  while ((Get-Date) -lt $deadline) {
    $result = & $Condition
    if ($result) { return $result }
    # Keeps the widget scene's backdrop window responsive while waiting.
    [System.Windows.Forms.Application]::DoEvents()
    Start-Sleep -Milliseconds 200
  }
  throw "Timed out waiting for $What."
}

function Find-Window([string]$Name) {
  $condition = New-Object System.Windows.Automation.PropertyCondition ($Automation::NameProperty), $Name
  $Automation::RootElement.FindFirst([System.Windows.Automation.TreeScope]::Children, $condition)
}

# Webviews fill their accessibility tree lazily, so the search is retried.
function Find-Control($Window, [string]$Name, [string]$Type) {
  Wait-Until "the '$Name' control" {
    foreach ($element in $Window.FindAll([System.Windows.Automation.TreeScope]::Descendants, [System.Windows.Automation.Condition]::TrueCondition)) {
      if ($element.Current.Name -eq $Name -and $element.Current.ControlType.ProgrammaticName -eq "ControlType.$Type") { return $element }
    }
  } -Seconds 10
}

# Whether a control is there now, without waiting for it.
function Test-Control($Window, [string]$Name) {
  foreach ($element in $Window.FindAll([System.Windows.Automation.TreeScope]::Descendants, [System.Windows.Automation.Condition]::TrueCondition)) {
    if ($element.Current.Name -eq $Name) { return $true }
  }
  $false
}

# Clicks a control with the mouse, as a person would: selecting it through UI
# Automation instead would leave a keyboard focus ring in the shot.
function Click-Control($Element) {
  $r = $Element.Current.BoundingRectangle
  [MagpieShot]::Click([int]($r.X + $r.Width / 2), [int]($r.Y + $r.Height / 2))
  $screen = [System.Windows.Forms.Screen]::PrimaryScreen.WorkingArea
  [MagpieShot]::SetCursorPos($screen.Right - 4, $screen.Top + 4) | Out-Null
  Start-Sleep -Milliseconds $Settle
}

function Save-Shot([System.Drawing.Bitmap]$Bitmap, [string]$Name) {
  $path = Join-Path $Media $Name
  $Bitmap.Save($path, [System.Drawing.Imaging.ImageFormat]::Png)
  $Bitmap.Dispose()
  Write-Host "  saved docs/media/$Name"
}

function Open-Popup {
  # The popup opens beside the pointer; keep the pointer off it afterwards so
  # no row shows its hover state.
  $screen = [System.Windows.Forms.Screen]::PrimaryScreen.WorkingArea
  [MagpieShot]::SetCursorPos($screen.Left + $screen.Width / 4, $screen.Top + $screen.Height / 5) | Out-Null
  [System.Windows.Forms.SendKeys]::SendWait('%+v')
  $popup = Wait-Until 'the popup' {
    $window = [MagpieShot]::GetForegroundWindow()
    if ([MagpieShot]::ProcessOf($window) -eq $script:App.Id) { $window }
  } -Seconds 10
  [MagpieShot]::SetCursorPos($screen.Right - 4, $screen.Top + 4) | Out-Null
  Start-Sleep -Milliseconds $Settle
  $popup
}

function Set-Theme([string]$Theme) {
  # A settings window closed a moment ago may still be on its way out.
  Wait-Until 'the previous settings window to close' { -not (Find-Window 'Magpie Settings') } -Seconds 10 | Out-Null
  $popup = $Automation::FromHandle((Open-Popup))
  Click-Control (Find-Control $popup 'Settings' 'Button')
  $settings = Wait-Until 'the settings window' { Find-Window 'Magpie Settings' } -Seconds 10
  # Its page loads after the window appears.
  Start-Sleep -Milliseconds ($Settle * 2)
  Click-Control (Find-Control $settings $Theme 'RadioButton')
  $settings
}

function Save-PopupShot([string]$Name, [int]$Down = 0, [switch]$Formatted) {
  $popup = Open-Popup
  for ($i = 0; $i -lt $Down; $i++) { [System.Windows.Forms.SendKeys]::SendWait('{DOWN}') }
  Start-Sleep -Milliseconds $Settle
  if ($Formatted) {
    Click-Control (Find-Control ($Automation::FromHandle($popup)) 'Formatted' 'RadioButton')
  }
  Save-Shot ([MagpieShot]::Capture($popup, $CornerRadius)) $Name
  [System.Windows.Forms.SendKeys]::SendWait('{ESC}')
}

# Types a search into the popup, which is in front.
function Search-Popup([string]$Text) {
  [System.Windows.Forms.SendKeys]::SendWait('^a')
  [System.Windows.Forms.SendKeys]::SendWait($Text)
  Start-Sleep -Milliseconds ($Settle * 2)
}

function Save-AiShots {
  $popup = $Automation::FromHandle((Open-Popup))
  Click-Control (Find-Control $popup 'Settings' 'Button')
  $settings = Wait-Until 'the settings window' { Find-Window 'Magpie Settings' } -Seconds 10
  # The section is at the end of the window.
  [System.Windows.Forms.SendKeys]::SendWait('{END}')
  Start-Sleep -Milliseconds $Settle
  Click-Control (Find-Control $settings 'Artificial intelligence' 'Button')
  Wait-Until 'the assistant' { Get-Process llama-server -ErrorAction SilentlyContinue } -Seconds 120 | Out-Null
  Write-Host "  indexing the demo history for $IndexingSeconds s"
  Start-Sleep -Seconds $IndexingSeconds
  [MagpieShot]::SetForegroundWindow([IntPtr]$settings.Current.NativeWindowHandle) | Out-Null
  # From the end, back up until the section's title shows.
  [System.Windows.Forms.SendKeys]::SendWait('{END}{UP 5}')
  Start-Sleep -Milliseconds $Settle
  Save-Shot ([MagpieShot]::Capture([IntPtr]$settings.Current.NativeWindowHandle, $CornerRadius)) 'settings-ai.png'
  [MagpieShot]::Close([IntPtr]$settings.Current.NativeWindowHandle)

  # Written in Portuguese, found in English by what it means.
  $popup = Open-Popup
  Search-Popup "estou de f$([char]0xE9)rias"
  Save-Shot ([MagpieShot]::Capture($popup, $CornerRadius)) 'search-meaning.png'
  # Found by the words in the screenshot and its description.
  Search-Popup 'appearance'
  Save-Shot ([MagpieShot]::Capture($popup, $CornerRadius)) 'search-images.png'
  # The assistant translating a clip before it is pasted.
  Search-Popup 'reaching out'
  [System.Windows.Forms.SendKeys]::SendWait('^e')
  Start-Sleep -Milliseconds $Settle
  Click-Control (Find-Control ($Automation::FromHandle($popup)) 'Spanish' 'Button')
  Start-Sleep -Milliseconds $Settle
  Wait-Until 'the translation' { -not (Test-Control ($Automation::FromHandle($popup)) "Working$([char]0x2026)") } -Seconds 60 | Out-Null
  Start-Sleep -Milliseconds $Settle
  Save-Shot ([MagpieShot]::Capture($popup, $CornerRadius)) 'compose.png'
  [System.Windows.Forms.SendKeys]::SendWait('{ESC}{ESC}')
}

function Save-WidgetScene([string]$Name) {
  $screen = [System.Windows.Forms.Screen]::PrimaryScreen.WorkingArea
  $backdrop = New-Object System.Windows.Forms.Form -Property @{
    FormBorderStyle = 'None'; StartPosition = 'Manual'; ShowInTaskbar = $false
    Bounds = $screen; BackColor = [System.Drawing.ColorTranslator]::FromHtml($BackdropColor)
  }
  $backdrop.Show(); $backdrop.Activate(); [System.Windows.Forms.Application]::DoEvents()
  try {
    $widgetRect = Wait-Until 'the widget' {
      foreach ($candidate in $Automation::RootElement.FindAll([System.Windows.Automation.TreeScope]::Children, (New-Object System.Windows.Automation.PropertyCondition ($Automation::ProcessIdProperty), $script:App.Id))) {
        $r = $candidate.Current.BoundingRectangle
        if ($candidate.Current.Name -eq 'Magpie' -and $r.Width -gt 0 -and $r.Width -eq $r.Height) { return $r }
      }
    } -Seconds 10
    # Click the bird's chest, as a person would.
    [MagpieShot]::Click([int]($widgetRect.X + $widgetRect.Width * 0.6), [int]($widgetRect.Y + $widgetRect.Height * 0.55))
    try {
      $popup = Wait-Until 'the popup' {
        $window = [MagpieShot]::GetForegroundWindow()
        if ([MagpieShot]::ProcessOf($window) -eq $script:App.Id) { $window }
      } -Seconds 10
    } catch {
      $front = [MagpieShot]::GetForegroundWindow()
      throw "Clicking the bird at $widgetRect did not bring the popup up; process $([MagpieShot]::ProcessOf($front)) is in front."
    }
    [MagpieShot]::SetCursorPos($screen.Right - 4, $screen.Top + 4) | Out-Null
    Start-Sleep -Milliseconds $Settle

    $popupRect = [MagpieShot]::VisibleBounds($popup)
    $margin = $SceneMargin * [MagpieShot]::GetDpiForWindow($popup) / 96
    $left = [Math]::Max($screen.Left, [Math]::Min($popupRect.Left, $widgetRect.X) - $margin)
    $top = [Math]::Max($screen.Top, [Math]::Min($popupRect.Top, $widgetRect.Y) - $margin)
    $right = [Math]::Min($screen.Right, [Math]::Max($popupRect.Right, $widgetRect.Right) + $margin)
    $bottom = [Math]::Min($screen.Bottom, [Math]::Max($popupRect.Bottom, $widgetRect.Bottom) + $margin)
    Save-Shot ([MagpieShot]::CaptureScreen((New-Object System.Drawing.Rectangle ([int]$left), ([int]$top), ([int]($right - $left)), ([int]($bottom - $top))))) $Name
    [System.Windows.Forms.SendKeys]::SendWait('{ESC}')
  } finally {
    $backdrop.Close()
  }
}

Assert-MagpieClosed
Initialize-DemoData
Invoke-Native 'Seeding the demo history' {
  cargo run --quiet -p magpie-core --example seed_demo -- $Manifest $IconsDir $FilesDir (Join-Path $DataDir 'history.sqlite3')
}
Invoke-Native 'Building the demo app' {
  pnpm --filter @magpie/desktop tauri build --debug --no-bundle --config $DemoConfig
}
New-Item -ItemType Directory -Force $Media | Out-Null

$script:App = Start-Process $Exe -PassThru
try {
  Wait-Until 'the demo app' { Find-Window 'Magpie' } | Out-Null
  Start-Sleep -Milliseconds $Settle

  Write-Host 'Dark theme'
  $settings = Set-Theme 'Dark'
  Save-Shot ([MagpieShot]::Capture([IntPtr]$settings.Current.NativeWindowHandle, $CornerRadius)) 'settings-dark.png'
  [MagpieShot]::Close([IntPtr]$settings.Current.NativeWindowHandle)
  Save-PopupShot 'popup-dark.png'

  Write-Host 'Light theme'
  $settings = Set-Theme 'Light'
  Save-Shot ([MagpieShot]::Capture([IntPtr]$settings.Current.NativeWindowHandle, $CornerRadius)) 'settings-light.png'
  [MagpieShot]::Close([IntPtr]$settings.Current.NativeWindowHandle)
  # The seventh clip is the formatted checklist, to show the rich preview.
  Save-PopupShot 'popup-light.png' -Down 6 -Formatted

  if (Test-Path $ModelsDir) {
    Write-Host 'Artificial intelligence'
    Save-AiShots
  } else {
    Write-Warning "No models in $ModelsDir; the artificial intelligence shots are skipped."
  }

  Write-Host 'Widget'
  Save-WidgetScene 'widget.png'
} finally {
  Stop-Process -Id $script:App.Id -ErrorAction SilentlyContinue
  Start-Sleep -Milliseconds 500
  foreach ($dir in $DataDir, $IconsDir, $FilesDir) {
    if (Test-Path $dir) { Remove-Item $dir -Recurse -Force }
  }
}
Write-Host 'Done. Look at every shot before committing it.'
