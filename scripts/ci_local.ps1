<#
  La CI en local, version Windows (PowerShell 5.1) du bloc bash.

  Usage, depuis n'importe où dans le dépôt :
    powershell -NoProfile -ExecutionPolicy Bypass -File scripts\ci_local.ps1

  Requis : Docker Desktop, Git for Windows (bash pour demo_matrix.sh), Node,
  Python, cargo-audit, cargo-modules (cargo install cargo-audit ; cargo install cargo-modules --locked).
  Journal des tests : target\tests.log (UTF-8).
  Détail des échecs à la fin : powershell -File scripts\ci_local.ps1 -Echecs
#>
param([switch]$Echecs)

$ErrorActionPreference = "Continue"
$Root = Split-Path -Parent $PSScriptRoot
$Log = Join-Path $Root "target\tests.log"
$Utf8 = New-Object System.Text.UTF8Encoding $false
# bash de Git for Windows, pas celui de WSL (C:\Windows\System32\bash.exe).
# git.exe est dans Git\cmd ou Git\mingw64\bin selon l'installation : remonter
# jusqu'au dossier qui contient bin\bash.exe.
$Bash = $null
$dossier = Split-Path -Parent (Get-Command git).Source
while ($dossier -and -not $Bash) {
    if (Test-Path (Join-Path $dossier "bin\bash.exe")) { $Bash = Join-Path $dossier "bin\bash.exe" }
    $dossier = Split-Path -Parent $dossier
}

# Détail de chaque échec (blocs « ---- nom stdout ---- »).
if ($Echecs) {
    $p = $false
    Get-Content $Log -Encoding UTF8 | ForEach-Object {
        if ($_ -eq "failures:") { $p = $true }
        if ($p) { $_ }
        if ($_ -like "test result:*") { $p = $false }
    } | more
    exit 0
}

function Write-Etape([string]$Titre, [switch]$Journal) {
    $ligne = "===== $Titre ====="
    Write-Host $ligne
    if ($Journal) { [IO.File]::AppendAllText($Log, "$ligne`n", $Utf8) }
}
function Write-Bilan([int]$Code) {
    if ($Code -eq 0) { Write-Host "   OK" } else { Write-Host "   ÉCHEC" -ForegroundColor Red }
}
# Lance une commande et ajoute sa sortie (stdout et stderr) au journal, sans la
# réencoder (une redirection PowerShell 5.1 l'écrirait en UTF-16).
function Invoke-Journal([string]$Commande) {
    cmd /s /c "$Commande >> `"$Log`" 2>&1"
    return $LASTEXITCODE
}

$AncienDbEngine = $env:DB_ENGINE
Push-Location $Root
try {
    # Bases de test Postgres (5433) et MySQL (3307) : sans elles, leurs tests
    # attendent le délai du pool puis échouent. Sans effet si elles tournent déjà.
    docker compose up -d --wait --remove-orphans
    # Chaque copie du projet travaille dans sa propre base `runique_test_<id>` :
    # le compte de test doit pouvoir les créer.
    docker compose exec -T mysql mysql -uroot -proot -e "GRANT ALL PRIVILEGES ON *.* TO 'runique'@'%' WITH GRANT OPTION; FLUSH PRIVILEGES;"
    $env:DB_ENGINE = "postgres"
    $Toutes = "orm,sqlite,postgres,mysql,all-databases,acme,admin,test-utils"

    Write-Etape "cargo fmt";      cargo fmt --all; Write-Bilan $LASTEXITCODE
    Write-Etape "clippy (CI)";    cargo clippy --all-targets --features $Toutes -- -D warnings; Write-Bilan $LASTEXITCODE
    Push-Location runique
    Write-Etape "clippy big-pk";  cargo clippy --all-targets --features big-pk -- -D warnings; Write-Bilan $LASTEXITCODE
    Write-Etape "clippy pk-uuid"; cargo clippy --all-targets --features pk-uuid -- -D warnings; Write-Bilan $LASTEXITCODE
    Pop-Location
    Write-Etape "build";          cargo build --verbose --features orm,sqlite,postgres,mysql,all-databases,acme,admin; Write-Bilan $LASTEXITCODE
    # Job « engines » : chaque moteur seul, comme le compile un utilisateur.
    Push-Location runique
    foreach ($e in "sqlite,admin", "postgres,admin", "mysql,admin") {
        Write-Etape "check $e";   cargo check --features $e; Write-Bilan $LASTEXITCODE
    }
    Write-Etape "doc (= docs.rs)"
    $env:RUSTDOCFLAGS = "-D warnings"
    cargo doc --no-deps --features all-databases,admin,acme; $c = $LASTEXITCODE
    Remove-Item Env:RUSTDOCFLAGS
    Write-Bilan $c
    Pop-Location
    # Lit .cargo/audit.toml (avis ignorés et pourquoi).
    Write-Etape "audit";          cargo audit; Write-Bilan $LASTEXITCODE
    Write-Etape "tests JS";       node --test "runique/tests/js/*.test.mjs"; Write-Bilan $LASTEXITCODE

    New-Item -ItemType Directory -Force target | Out-Null
    [IO.File]::WriteAllText($Log, "", $Utf8)
    # Job « test », jeu « all features » : tout le workspace sauf demo-app.
    # Depuis runique/ : cargo ne lit runique/.cargo/config.toml que de là.
    Push-Location runique
    Write-Etape "cargo test --workspace (sans demo-app), all features" -Journal
    Write-Bilan (Invoke-Journal "cargo test --verbose --workspace --exclude demo-app --exclude migration --features $Toutes")
    # Job « test », les trois autres jeux : le framework seul.
    foreach ($f in "big-pk,all-databases,admin", "pk-uuid,all-databases,admin", "all-databases") {
        Write-Etape "cargo test --features $f" -Journal
        Write-Bilan (Invoke-Journal "cargo test --verbose --features $f")
    }
    Pop-Location

    # Job « demo » : demo-app pour chaque moteur et chaque type de clé. Les trois
    # moteurs en parallèle, chacun dans sa copie (target\ci-demo\copies\<moteur>\) :
    # le dépôt n'est pas touché. Équivalent de scripts/demo_parallel.sh, dont
    # rsync et setsid manquent sous Windows.
    # Suivre un moteur : Get-Content target\ci-demo\logs\postgres.log -Wait
    Write-Etape "demo-app, 3 moteurs × 3 clés" -Journal
    $Copies = Join-Path $Root "target\ci-demo\copies"
    $Logs = Join-Path $Root "target\ci-demo\logs"
    New-Item -ItemType Directory -Force $Copies, $Logs | Out-Null
    $env:DEMO_COMPOSE_ROOT = $Root
    $lances = @()
    foreach ($moteur in "postgres", "mysql", "sqlite") {
        $copie = Join-Path $Copies $moteur
        # target\ de la copie est gardé : c'est son cache de compilation.
        robocopy $Root $copie /MIR /XD (Join-Path $Root "target") (Join-Path $Root ".git") (Join-Path $copie "target") (Join-Path $copie ".git") /XF ".env*" /NFL /NDL /NJH /NJS /NP | Out-Null
        if ($LASTEXITCODE -ge 8) { Write-Host "ECHEC: copie du dépôt pour $moteur"; continue }
        $journal = Join-Path $Logs "$moteur.log"
        $proc = Start-Process cmd.exe -ArgumentList "/s /c `"`"$Bash`" `"$copie\scripts\demo_matrix.sh`" $moteur > `"$journal`" 2>&1`"" -NoNewWindow -PassThru
        $null = $proc.Handle  # sans lui, ExitCode reste vide
        $lances += [pscustomobject]@{ Moteur = $moteur; Proc = $proc; Journal = $journal }
        Write-Host "--- $moteur lancé (journal : $journal) ---"
    }
    $demo = if ($lances.Count -eq 3) { 0 } else { 1 }
    foreach ($l in $lances) {
        $l.Proc.WaitForExit()
        if ($l.Proc.ExitCode -ne 0) { $demo = 1 }
        [IO.File]::AppendAllText($Log, "`n================== journal $($l.Moteur) ==================`n", $Utf8)
        [IO.File]::AppendAllText($Log, [IO.File]::ReadAllText($l.Journal), $Utf8)
    }
    Remove-Item Env:DEMO_COMPOSE_ROOT
    Write-Bilan $demo

    # Ignoré par défaut : génère un projet avec `runique new` et le compile en entier.
    Write-Etape "projet généré par runique new" -Journal
    Push-Location runique\runique_cli
    Write-Bilan (Invoke-Journal "cargo test --lib --features all-databases the_generated_project_compiles -- --ignored")
    Pop-Location
    # Un vrai makemigrations puis un vrai `migration up`, sur les trois moteurs.
    Write-Etape "fumée migrations" -Journal
    Write-Bilan (Invoke-Journal "powershell -NoProfile -ExecutionPolicy Bypass -File scripts\smoke_migrations.ps1")

    # Index d'architecture (hors CI) : l'arbre des modules de `runique`, puis
    # `.claude/architecture_quick.md`. Installer une fois : cargo install cargo-modules --locked
    # (sans --locked, la compilation échoue : dépendances unicode incompatibles).
    Write-Etape "index d'architecture"
    $brut = Join-Path $Root "target\architecture_brut.txt"
    Push-Location runique
    cmd /s /c "cargo modules structure --lib --package runique --features $Toutes > `"$brut`""
    $c = $LASTEXITCODE
    Pop-Location
    if ($c -eq 0) {
        $texte = [IO.File]::ReadAllText($brut, $Utf8) -replace "\x1b\[[0-9;]*m", "" -replace "\x1b\][^\x07]*\x07", "" -replace "^\r?\n", ""
        $texte += "`nGénéré le $(Get-Date -Format 'yyyy-MM-dd HH:mm')`n"
        [IO.File]::WriteAllText((Join-Path $Root "architecture_current.txt"), $texte, $Utf8)
        python .claude/tools/architecture_quick.py; $c = $LASTEXITCODE
    }
    Write-Bilan $c

    # Index des helpers (hors CI, sans cargo) : `.claude/helpers.md`.
    Write-Etape "index des helpers"
    python .claude/tools/helpers_index.py; Write-Bilan $LASTEXITCODE

    Write-Host ""
    Write-Host "===== Résumé : lots lancés, tests en échec, erreurs de compilation, panics ====="
    Select-String -Path $Log -Encoding UTF8 -Pattern '^=====+ |^OK: |^ECHEC: |^test .* FAILED$|^test result: FAILED|^error(\[E[0-9]+\])?:|panicked at' |
        ForEach-Object { "$($_.LineNumber):$($_.Line)" }
    Write-Host ""
    Write-Host "Détail des échecs : powershell -File scripts\ci_local.ps1 -Echecs"
}
finally {
    $env:DB_ENGINE = $AncienDbEngine
    Pop-Location
}
