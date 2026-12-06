# Demande du 05/12 : la suite complète de runique-cli (avec les changements
# de create_superuser, non commités) dès que la passe de mutants est finie.
$ErrorActionPreference = 'Continue'
$root = 'C:\Users\allio\Desktop\runique'
$m = Join-Path $root '.claude\mutants'
$log = Join-Path $m 'surveillance.log'
$out = Join-Path $m 'tests-apres-passe.log'
function Log($s) { Add-Content $log "$(Get-Date -Format 'dd/MM HH:mm')  tests: $s" -Encoding ASCII }

Log 'attend la fin de la passe pour lancer la suite runique-cli'
while ($true) {
    Start-Sleep -Seconds 60
    $fin = Join-Path $m 'fin'
    if (Test-Path $fin) { break }
}
# Laisse le processus de passe se terminer.
Start-Sleep -Seconds 30
Set-Location $root
foreach ($line in Get-Content (Join-Path $root 'runique\.env.test') -ErrorAction SilentlyContinue) {
    if ($line -match '^\s*([A-Za-z_][A-Za-z0-9_]*)\s*=\s*(.*?)\s*$') {
        Set-Item "env:$($Matches[1])" $Matches[2].Trim('"', "'")
    }
}
Log 'suite runique-cli lancee'
cmd /c "cargo test -p runique-cli --features runique/all-databases,runique/test-utils,runique/admin > `"$out`" 2>&1"
$code = $LASTEXITCODE
Log "suite runique-cli finie, code $code (journal tests-apres-passe.log)"
