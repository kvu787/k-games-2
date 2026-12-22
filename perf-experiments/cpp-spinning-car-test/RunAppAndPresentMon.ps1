param([string]$Exe, [int]$Seconds = 4)
Set-StrictMode -Version Latest
$ErrorActionPreference = 'Stop'
$out = "$PSScriptRoot\fpsrun"
$src = Get-Content "$PSScriptRoot\launch.ps1" -Raw; $from = $src.IndexOf('Add-Type -TypeDefinition')
Invoke-Expression ($src.Substring($from, $src.IndexOf("'@", $src.IndexOf("@'")) + 2 - $from))
$pm = "$env:UserProfile\Program\PresentMon-2.6.1-x64.exe"
$env:CPP_SPINNING_CAR_TEST_LOG_DIRECTORY = "$out\log"
function Get-Title($w) { $t = [Text.StringBuilder]::new(512); [void][L]::GetWindowTextW($w, $t, 512); $t.ToString() }
$before = [L]::GetForegroundWindow(); $orders = @(('covered', 'moving', 'still'), ('still', 'covered', 'moving'), ('moving', 'still', 'covered'))
for ($run = 1; $run -le 3; $run++) {
    $pi = [L]::Start("`"$Exe`"", $null, 0, (Split-Path $Exe))
    try {
        $w = [IntPtr]::Zero; $sw = [Diagnostics.Stopwatch]::StartNew()
        while ($w -eq [IntPtr]::Zero -and $sw.Elapsed.TotalSeconds -lt 15) { Start-Sleep -Milliseconds 50; $w = [L]::Find($pi.pid, 'CppSpinningCarTestWindow') }
        if ($w -eq [IntPtr]::Zero) { throw 'no window' }
        Start-Sleep -Milliseconds 500
        foreach ($c in $orders[$run - 1]) {
            $wantStill = $c -eq 'still'
            if (((Get-Title $w) -clike '*Car: Stationary*') -ne $wantStill) { [void][L]::PostMessageW($w, 0x100, [IntPtr]0x53, [IntPtr]::Zero) }
            # Never activated: -1 is topmost, 1 is beneath every other window.
            [void][L]::SetWindowPos($w, [IntPtr]::new($(if ($c -eq 'covered') { 1 } else { -1 })), 0, 0, 0, 0, 0x53)
            Start-Sleep -Milliseconds 900
            if (((Get-Title $w) -clike '*Car: Stationary*') -ne $wantStill) { "run $run ${c}: WRONG STATE $(Get-Title $w)" }
            $p = Start-Process $pm -ArgumentList "--process_id $($pi.pid) --session_name ClaudeFps --set_circular_buffer_size 65536 --no_console_stats --timed $Seconds --terminate_after_timed --output_file `"$out\$c-$run.csv`"" -PassThru -WindowStyle Hidden -RedirectStandardError "$out\$c-$run.err" -RedirectStandardOutput "$out\$c-$run.out"
            if ($run -eq 3) { Start-Sleep -Milliseconds ($Seconds * 500); "$c gpu: $(nvidia-smi --query-gpu=pstate,clocks.gr,power.draw,temperature.gpu,utilization.gpu --format=csv,noheader)" }
            if (-not $p.WaitForExit(($Seconds + 15) * 1000)) { $p.Kill(); 'PresentMon timed out' }
            if ([L]::GetForegroundWindow() -ne $before) { "run $run ${c}: focus changed" }
        }
        [void][L]::PostMessageW($w, 0x10, [IntPtr]::Zero, [IntPtr]::Zero)
    } finally {
        if ([L]::WaitForSingleObject($pi.p, 5000) -ne 0) { [void][L]::TerminateProcess($pi.p, 99); 'had to stop the app' }
        $code = [uint32]0; [void][L]::GetExitCodeProcess($pi.p, [ref]$code); if ($code) { "exit $code" }
    }
}
