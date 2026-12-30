param(
 [Parameter(Mandatory=$true)][string]$Exe,
 [int]$Seconds=60
)
$ErrorActionPreference='Stop'
Add-Type -TypeDefinition @"
using System;
using System.Runtime.InteropServices;
public static class FlashShotTest {
 [DllImport("user32.dll", CharSet=CharSet.Unicode)] public static extern IntPtr FindWindow(string name, string caption);
 [DllImport("user32.dll")] public static extern uint GetWindowThreadProcessId(IntPtr hwnd, out uint id);
 [DllImport("user32.dll")] public static extern bool PostMessage(IntPtr hwnd,uint msg,IntPtr w,IntPtr l);
}
"@
if([FlashShotTest]::FindWindow('FlashShot.App.v1','FlashShot') -ne [IntPtr]::Zero) {throw 'FlashShot is already running.'}
$app=Start-Process -FilePath (Resolve-Path -LiteralPath $Exe).Path -PassThru -WindowStyle Hidden
$ownerId=[uint32]0
try {
 for($i=0;$i -lt 100;$i++){
  Start-Sleep -Milliseconds 100
  if($app.HasExited){throw 'The app exited before the tray became ready.'}
  $window=[FlashShotTest]::FindWindow('FlashShot.App.v1','FlashShot')
  if($window -ne [IntPtr]::Zero){[void][FlashShotTest]::GetWindowThreadProcessId($window,[ref]$ownerId);if($ownerId -eq $app.Id){break}}
 }
 if($ownerId -ne $app.Id){throw 'Unable to find the test process window.'}
 Write-Output "FlashShot HWND ready. Process $ownerId."
 Start-Sleep -Seconds 3
 $app.Refresh()
 $cpu=$app.TotalProcessorTime.TotalSeconds
 $clock=[Diagnostics.Stopwatch]::StartNew()
 Start-Sleep -Seconds $Seconds
 $app.Refresh()
 if($app.HasExited){throw 'FlashShot stopped during the sample.'}
 $delta=$app.TotalProcessorTime.TotalSeconds-$cpu
 [pscustomobject]@{
  IdleSeconds=[math]::Round($clock.Elapsed.TotalSeconds,2)
  CpuSeconds=[math]::Round($delta,4)
  WorkingSetMiB=[math]::Round($app.WorkingSet64/1MB,2)
  PrivateBytesMiB=[math]::Round($app.PrivateMemorySize64/1MB,2)
 } | Format-List
} finally {
 if($ownerId -eq $app.Id -and !$app.HasExited){
  [void][FlashShotTest]::PostMessage($window,16,[IntPtr]::Zero,[IntPtr]::Zero)
  if(!$app.WaitForExit(4000)){throw 'The test process did not close in time.'}
  Write-Output "Exit code $($app.ExitCode)"
 }
}
