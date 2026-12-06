# La passe de mutants de la crate runique sous Windows natif : l'équivalent de
# scripts/mutants.sh, sans systemd. Elle juge une copie figée des sources, pas
# l'arbre de travail : un chantier en cours ne la fait pas échouer.
#
#   .claude\mutants\mutants.ps1 figer            copie les sources actuelles pour la passe (tests verts d'abord)
#   .claude\mutants\mutants.ps1 base             lance la suite sans mutant sur la copie figée, avec les
#                                        features de la passe : à faire une fois sur une nouvelle machine
#   .claude\mutants\mutants.ps1 voir             lance la passe dans ce terminal ; Ctrl+C l'arrête,
#                                        elle reprendra où elle en était
#   .claude\mutants\mutants.ps1 lancer           la lance en arrière-plan, sans fenêtre
#   .claude\mutants\mutants.ps1 arreter          arrête la passe en arrière-plan ; rien n'est perdu
#   .claude\mutants\mutants.ps1 etat             où elle en est, module par module
#   .claude\mutants\mutants.ps1 etat <module>    les ratés et les délais d'un module
#   .claude\mutants\mutants.ps1 surveiller       un contrôle : relance Docker, VS Code et la passe s'ils sont tombés
#   .claude\mutants\mutants.ps1 surveillance-on  ce contrôle toutes les 15 min (tâche planifiée Windows)
#   .claude\mutants\mutants.ps1 surveillance-off retire la tâche
#   .claude\mutants\mutants.ps1 apres-fin        une passe terminée, refige les sources actuelles et relance
#   .claude\mutants\mutants.ps1 rapport          les ratés et les délais en Markdown (.claude\mutants\rapport-rates.md)
#   .claude\mutants\mutants.ps1 archiver         une passe terminée : copie ses résultats dans archives\<date>-<commit>
#                                        et rouvre chaque module pour la passe suivante (qui
#                                        reprend avec --iterate : ce qui était attrapé est sauté)
#   .claude\mutants\mutants.ps1 comparer [arch]  ratés corrigés, restés et nouveaux entre une archive
#                                        (la dernière par défaut) et les résultats actuels
#
# Le script vit dans .claude\ (ignoré par git) : un pull ne le touche pas.
#
# Entre deux versions : passe terminée → archiver → git pull → figer → lancer,
# puis comparer une fois la nouvelle passe finie.
#
# Prérequis :
#   cargo install --locked cargo-mutants
#   docker compose up -d --wait          (Postgres 5433, MySQL 3307)
#   runique\.env.test avec DATABASE_URL_PG et DATABASE_URL_MYSQL (docs/fr/TESTING.fr.md) :
#   sans lui, les tests Postgres et MySQL rendent la main sans rien vérifier et
#   les mutants qu'ils seuls attrapent sont comptés « ratés ».
#
# Moteurs et features :
# - `all-databases` (.cargo/mutants.toml) compile les trois moteurs dans le même
#   binaire ; c'est .env.test qui fait tourner les tests sur Postgres et MySQL,
#   SQLite n'a besoin de rien. Une seule passe couvre donc les trois moteurs.
# - `big-pk` et `pk-uuid` s'excluent et changent le code compilé de quelques
#   fichiers : sans elles, un mutant dans une branche `cfg` éteinte compile à
#   l'identique et passe pour « raté ». Deux passes de plus, limitées à ces
#   fichiers ($pkFiles), les jugent avec chaque feature.
# - `acme` n'est pas jugé : il n'est compilé qu'avec sa feature, et les deux
#   tiers de ses mutants demandent un serveur ACME en face.
#
# Parallélisme : `--jobs` mutants jugés à la fois, chacun dans sa propre copie
# du projet avec sa propre base Postgres et MySQL (tests/helpers/db_isolation.rs).
# Mesuré sous Linux : environ 14 Go par mutant (4 Go de mémoire propre, 11 Go
# de dossier de compilation). Mesuré ici (02/12/2026, 64 Go, 16 fils) avec 3 : 25 Go libres au plus bas, processeur à 44 % en moyenne, compilation 6 min et tests 4 min 30 par mutant ; puis avec 5 : 32 Go libres, processeur à 73 %, tests chargés 340 s pour un délai de 650 s ; puis avec 6 (03/12) : 39 Go libres, processeur à 67 %, saturé 17 % du temps ; d'où 8 par défaut. Windows n'a pas de
# plafond mémoire comme MemoryMax : seul ce nombre limite, et la passe tourne
# en priorité basse pour laisser la machine utilisable. Compter aussi 11 Go de
# disque par copie.
#
# Variables d'environnement :
#   RUNIQUE_MUTANTS_JOBS   mutants à la fois (8 par défaut)
#   RUNIQUE_MUTANTS_TMP    où cargo-mutants crée ses copies (target\mutants-tmp par défaut) ;
#                          à mettre hors de l'analyse de Defender, comme target\
#
# Les résultats et la copie figée sont dans .claude\mutants\, hors de target\ :
# un `cargo clean` ne les emporte pas.
param(
    [Parameter(Position = 0)][string]$Command = 'etat',
    [Parameter(Position = 1)][string]$Module
)

# Pas 'Stop' : sous PowerShell 5.1, la sortie d'erreur de cargo ou docker
# redirigée vers un fichier deviendrait une erreur fatale. Les codes de
# sortie sont vérifiés à la main.
$ErrorActionPreference = 'Continue'
# Le script est dans <racine>\.claude\mutants\.
$root = Split-Path -Parent (Split-Path -Parent $PSScriptRoot)
$state = Join-Path $root '.claude\mutants'
$archives = Join-Path $state 'archives'
$copy = Join-Path $state 'sources'
$results = Join-Path $state 'resultats'
$pidFile = Join-Path $state 'passe.pid'
$busy = Join-Path $state 'verification-en-cours'
# Écrit par la passe quand elle s'arrête d'elle-même (« terminée » ou « code 4 ») :
# sans lui, une passe lancée (passe.pid) qui ne tourne plus est tombée.
$endFile = Join-Path $state 'fin'
$watchLog = Join-Path $state 'surveillance.log'
$restarts = Join-Path $state 'relances'
$task = 'runique-mutants-surveillance'
$maxRestarts = 5
# Posé par `apres-fin` : la surveillance refige et relance une fois la passe terminée.
$nextFile = Join-Path $state 'relancer-apres-fin'

$jobs = 8
if ($env:RUNIQUE_MUTANTS_JOBS) { $jobs = [int]$env:RUNIQUE_MUTANTS_JOBS }
$tmp = Join-Path $root 'target\mutants-tmp'
if ($env:RUNIQUE_MUTANTS_TMP) { $tmp = $env:RUNIQUE_MUTANTS_TMP }

# Les fichiers de src/ dont le code compilé dépend de `big-pk` ou `pk-uuid`
# (grep 'feature = "big-pk"\|feature = "pk-uuid"' runique/src).
$pkFiles = @(
    'runique/src/auth/gate/save.rs',
    'runique/src/auth/gate/test_support.rs',
    'runique/src/auth/migrations_table.rs',
    'runique/src/auth/permissions/group.rs',
    'runique/src/auth/user.rs',
    'runique/src/schema/pk.rs'
)

function Get-PassProcess {
    if (-not (Test-Path $pidFile)) { return $null }
    $id = [int](Get-Content $pidFile -Raw)
    return Get-Process -Id $id -ErrorAction SilentlyContinue
}

function Test-Running {
    if (Get-PassProcess) { return $true }
    return [bool](Get-Process cargo-mutants -ErrorAction SilentlyContinue)
}

function Assert-NotBusy {
    if (Test-Path $busy) {
        Write-Host "une vérification est en cours ($(Get-Content $busy -Raw)) : attendre qu'elle rende"
        exit 1
    }
}

function Import-EnvTest {
    $file = Join-Path $root 'runique\.env.test'
    if (-not (Test-Path $file)) {
        Write-Host "runique\.env.test absent : les tests Postgres et MySQL seront sautés"
        return
    }
    foreach ($line in Get-Content $file) {
        if ($line -match '^\s*([A-Za-z_][A-Za-z0-9_]*)\s*=\s*(.*?)\s*$') {
            Set-Item "env:$($Matches[1])" $Matches[2].Trim('"', "'")
        }
    }
}

function Assert-Ready {
    if (-not (Test-Path $copy)) {
        Write-Host "pas de copie figée : .claude\mutants\mutants.ps1 figer d'abord"
        exit 1
    }
    if (-not (Get-Command cargo-mutants -ErrorAction SilentlyContinue)) {
        Write-Host "cargo-mutants absent : cargo install --locked cargo-mutants"
        exit 1
    }
}

# Un module : `cargo mutants` sur les fichiers donnés. Sort de la passe si la
# suite échoue sans mutant (code 4) : aucun verdict ne vaudrait rien.
function Invoke-Pass([string]$name, [string[]]$extra, [string]$package = 'runique') {
    $out = Join-Path $results $name
    New-Item -ItemType Directory -Force $out | Out-Null
    $log = Join-Path $out 'run.log'
    # Un module jugé jusqu'au bout n'est pas repris après une relance : sa
    # suite sans mutant et ses ratés coûteraient de longues minutes pour rien.
    $done = Join-Path $out 'termine'
    if (Test-Path $done) { return }
    $cargoArgs = @('mutants', '-p', $package, '--no-shuffle', '--iterate', '--jobs', $jobs, '-o', $out) + $extra
    # runique-cli : la suite sans mutant prend ~55 s machine calme, d'où un délai
    # auto de 168 s ; sous 8 copies ses tests (qui compilent des crates de
    # migration) dépassent 160 s : 58 faux délais mesurés le 04/12. Délai fixé.
    if ($package -eq 'runique-cli') { $cargoArgs += @('--timeout', '600') }
    # runique : délai auto ~750 s ; sous 8 copies, les tests de hachage (Scrypt,
    # Argon2, Bcrypt) le dépassaient : 13 faux délais dans auth le 06/12.
    else { $cargoArgs += @('--timeout', '1500') }
    if (-not $env:RUNIQUE_MUTANTS_BACKGROUND) {
        Write-Host "== $name"
        & cargo @cargoArgs
    } else {
        # Par cmd : PowerShell 5.1 écrirait le journal en UTF-16 et envelopperait
        # chaque ligne de la sortie d'erreur de cargo dans une NativeCommandError.
        $line = ($cargoArgs | ForEach-Object { if ("$_" -match '[\s*]') { "`"$_`"" } else { "$_" } }) -join ' '
        cmd /c "cargo $line >> `"$log`" 2>&1"
    }
    $code = $LASTEXITCODE
    # 0 : tout attrapé ; 2 : des ratés ; 3 : des délais. Le module a été jugé
    # jusqu'au bout. Tout autre code (arrêt, 4) le laisse à reprendre.
    if ($code -in 0, 2, 3) { Get-Date -Format 'dd/MM HH:mm' | Set-Content $done }
    Add-Content $log "code de sortie: $code ($(Get-Date -Format 'dd/MM HH:mm'))" -Encoding UTF8
    if ($code -eq 4) {
        "code 4 dans $name ($(Get-Date -Format 'dd/MM HH:mm')) : la suite échoue sans mutant" | Set-Content $endFile
        exit 4
    }
}

function Invoke-AllPasses {
    Assert-Ready
    Set-Location $copy
    Import-EnvTest
    New-Item -ItemType Directory -Force $tmp, $results | Out-Null
    # cargo-mutants crée ses copies dans le dossier temporaire du système.
    $env:TMP = $tmp
    $env:TEMP = $tmp
    # Chaque copie compile avec une part des fils, pas avec tous : 16 `rustc`
    # par copie ralentiraient les tests des autres jusqu'aux délais. Mais pas
    # une part stricte non plus : les copies ne compilent pas en même temps
    # (la plupart sont en tests, qui attendent les bases plus qu'ils ne
    # calculent). Mesuré le 02/12/2026 : à 6 copies et 2 fils chacune, la
    # compilation d'un mutant attrapé passait de 72 s à 162 s. D'où 1,5 fois la part.
    if (-not $env:CARGO_BUILD_JOBS) {
        $env:CARGO_BUILD_JOBS = [Math]::Max(2, [int][Math]::Ceiling(1.5 * [Environment]::ProcessorCount / $jobs))
    }
    # Sans informations de débogage : l'édition de liens MSVC du gros binaire de
    # test passait de longues minutes à écrire les PDB, et une copie pesait
    # 15 Go. Aucun test ne lit une backtrace : les verdicts sont les mêmes.
    if (-not $env:CARGO_PROFILE_DEV_DEBUG) { $env:CARGO_PROFILE_DEV_DEBUG = '0' }
    if (-not $env:CARGO_PROFILE_TEST_DEBUG) { $env:CARGO_PROFILE_TEST_DEBUG = '0' }
    # rust-lld (livré avec rustup) à la place de link.exe : l'édition de liens
    # du gros binaire de test est la plus longue étape d'une compilation de mutant.
    if (-not $env:CARGO_TARGET_X86_64_PC_WINDOWS_MSVC_LINKER) {
        $env:CARGO_TARGET_X86_64_PC_WINDOWS_MSVC_LINKER = 'rust-lld'
    }
    # Les compilations et les tests héritent de cette priorité.
    (Get-Process -Id $PID).PriorityClass = 'BelowNormal'

    # La CLI d'abord (runique-cli : makemigration, migrate, create-superuser…),
    # là où le code bouge le plus. Mesuré le 03/12/2026 : 1 944 mutants, dont
    # 1 556 dans migration/. Les features de .cargo/mutants.toml (runique/…)
    # passent : runique-cli dépend de runique.
    $cli = 'runique/runique_cli/src'
    $mig = "$cli/migration"
    # migration/ (makemigration) est encore en chantier : RUNIQUE_MUTANTS_MIGRATION=0
    # la saute si ses ratés du moment ne valent pas le jour de passe qu'ils coûtent.
    if ($env:RUNIQUE_MUTANTS_MIGRATION -ne '0') {
        Invoke-Pass 'cli-builder_data' @('-f', "$mig/builder_data/**") 'runique-cli'
        Invoke-Pass 'cli-data' @('-f', "$mig/data/**") 'runique-cli'
        Invoke-Pass 'cli-orchestrator' @('-f', "$mig/orchestrator/**") 'runique-cli'
        Invoke-Pass 'cli-migration' @('-f', "$mig/**", '-e', "$mig/builder_data/**", '-e', "$mig/data/**",
            '-e', "$mig/orchestrator/**") 'runique-cli'
    }
    Invoke-Pass 'cli-autres' @('-f', "$cli/**", '-e', "$mig/**") 'runique-cli'

    $src = 'runique/src'
    Invoke-Pass 'router' @('-f', "$src/router/**")
    Invoke-Pass 'autres' @('-f', "$src/engine/**", '-f', "$src/flash/**", '-f', "$src/mailer/**",
        '-f', "$src/utils/**", '-f', "$src/atomic.rs", '-f', "$src/lib.rs", '-f', "$src/versions.rs")
    foreach ($m in 'http', 'config', 'errors', 'macros', 'runique_test', 'log', 'templates', 'db',
        'security', 'schema', 'app', 'middleware', 'auth', 'admin', 'forms') {
        Invoke-Pass $m @('-f', "$src/$m/**")
    }
    # Les branches propres à chaque type de clé. Les features s'ajoutent à
    # celles de .cargo/mutants.toml.
    $files = $pkFiles | ForEach-Object { '-f'; $_ }
    Invoke-Pass 'pk-big' (@('--features', 'runique/big-pk') + $files)
    Invoke-Pass 'pk-uuid' (@('--features', 'runique/pk-uuid') + $files)
    "terminée le $(Get-Date -Format 'dd/MM HH:mm')" | Set-Content $endFile
}

function Start-Background {
    Remove-Item $endFile -ErrorAction SilentlyContinue
    Remove-Item (Join-Path $state 'rapport-ecrit') -ErrorAction SilentlyContinue
    $env:RUNIQUE_MUTANTS_BACKGROUND = '1'
    $p = Start-Process powershell -WindowStyle Hidden -PassThru -ArgumentList @(
        '-NoProfile', '-ExecutionPolicy', 'Bypass', '-File', "`"$PSCommandPath`"", 'passe')
    Set-Content $pidFile $p.Id
    return $p.Id
}

# Tuée d'un coup, cargo-mutants ne retire pas ses copies (11 Go chacune).
# Les résultats sont dans .claude\mutants\, pas ici.
function Clear-MutantCopies {
    if (-not (Test-Path $tmp)) { return 0 }
    Start-Sleep -Seconds 2   # le temps que Windows relâche les fichiers des processus tués
    Get-ChildItem $tmp -Directory -Filter 'cargo-mutants-*' |
        Remove-Item -Recurse -Force -ErrorAction SilentlyContinue
    return @(Get-ChildItem $tmp -Directory -Filter 'cargo-mutants-*').Count
}

function Write-WatchLog([string]$msg) {
    $line = "$(Get-Date -Format 'dd/MM HH:mm')  $msg"
    Add-Content $watchLog $line
    Write-Host $line
}

# Un contrôle : Docker, VS Code, la passe. Relance ce qui est tombé.
function Invoke-Watch {
    Set-Location $root
    # 1. Le moteur Docker, puis les deux bases.
    docker info *> $null
    if ($LASTEXITCODE -ne 0) {
        Write-WatchLog 'docker arrêté : démarrage de Docker Desktop'
        Start-Process "$env:ProgramFiles\Docker\Docker\Docker Desktop.exe"
        for ($i = 0; $i -lt 90; $i++) {
            Start-Sleep -Seconds 2
            docker info *> $null
            if ($LASTEXITCODE -eq 0) { break }
        }
    }
    # `--no-recreate` : un docker-compose.yml modifié (pull, essai) ne doit pas
    # recréer une base qui tourne en pleine passe ; ses bases de test
    # disparaîtraient, et les tests qui tombent compteraient des mutants « attrapés ».
    docker compose up -d --wait --no-recreate postgres mysql *> $null
    if ($LASTEXITCODE -ne 0) { Write-WatchLog 'bases Docker injoignables : passe non relancée'; return }

    # 2. VS Code.
    if (-not (Get-Process Code -ErrorAction SilentlyContinue)) {
        Write-WatchLog 'VS Code fermé : relancé'
        Start-Process "$env:LOCALAPPDATA\Programs\Microsoft VS Code\Code.exe" -ArgumentList "`"$root`""
    }

    # 3. La passe. Rien à faire si elle n'a pas été lancée par `lancer`, si
    # elle tourne, ou si elle s'est arrêtée d'elle-même.
    if (-not (Test-Path $pidFile)) { return }
    if (Test-Running) {
        Remove-Item $restarts -ErrorAction SilentlyContinue
        Write-WatchLog 'passe en cours'
        return
    }
    if (Test-Path $endFile) {
        $end = (Get-Content $endFile -Raw).Trim()
        # Une passe sur une nouvelle version, demandée d'avance : seulement après
        # une passe terminée, jamais après un code 4.
        if ($end -like 'terminée*' -and (Test-Path $nextFile)) {
            Remove-Item $nextFile
            # Le rapport d'abord (il part dans l'archive avec les résultats),
            # puis l'archive, qui rouvre chaque module : `--iterate` saute
            # encore ce qui était attrapé et n'a pas bougé.
            $report = Join-Path $state 'rapport-rates.md'
            $n = Write-MissedReport $results $report
            Write-WatchLog "passe $end ; rapport des ratés ($n) : $report"
            Save-Pass | Out-Null
            Write-WatchLog "résultats archivés dans $archives"
            & $PSCommandPath figer | Out-Null
            Remove-Item $restarts -ErrorAction SilentlyContinue
            $id = Start-Background
            Write-WatchLog "nouvelle passe sur les sources du $(Get-Content (Join-Path $state 'figee-le') -Raw) (pid $id)"
            return
        }
        # Sans relance demandée : le rapport des ratés, une seule fois par passe.
        $report = Join-Path $state 'rapport-rates.md'
        $reported = Join-Path $state 'rapport-ecrit'
        if ($end -like 'terminée*' -and -not (Test-Path $reported)) {
            $n = Write-MissedReport $results $report
            $end | Set-Content $reported
            Write-WatchLog "passe $end ; rapport des ratés ($n) : $report"
            return
        }
        Write-WatchLog "passe arrêtée : $end"
        return
    }
    $n = 0
    if (Test-Path $restarts) { $n = [int](Get-Content $restarts -Raw) }
    if ($n -ge $maxRestarts) {
        Write-WatchLog "passe tombée, $n relances sans tenir un contrôle : plus de relance automatique"
        return
    }
    $left = Clear-MutantCopies
    Set-Content $restarts ($n + 1)
    $id = Start-Background
    Write-WatchLog "passe tombée : relancée (pid $id, relance $($n + 1)/$maxRestarts, $left copie(s) verrouillée(s))"
}

# Les ratés et les délais d'une passe, en Markdown, écrits pour un modèle
# (Claude) sur la machine de dev : la tâche et sa méthode d'abord, puis un bloc
# balisé par mutant, avec son diff et la commande qui le rejuge seul.
function Write-MissedReport([string]$from, [string]$to) {
    $version = Join-Path $state 'version'
    $frozen = Join-Path $state 'figee-le'
    $entries = New-Object System.Collections.Generic.List[string]
    $summary = New-Object System.Collections.Generic.List[string]
    $total = 0
    foreach ($m in (Get-ChildItem $from -Directory | Sort-Object Name)) {
        $file = Join-Path $m.FullName 'mutants.out\outcomes.json'
        if (-not (Test-Path $file)) { continue }
        $json = ConvertFrom-Json (Get-Content $file -Raw -Encoding UTF8)
        $bad = @($json.outcomes | Where-Object { $_.summary -in 'MissedMutant', 'Timeout' })
        foreach ($o in $bad) {
            $total++
            $id = 'M{0:d3}' -f $total
            $mu = $o.scenario.Mutant
            $kind = if ($o.summary -eq 'Timeout') { 'délai' } else { 'raté' }
            $what = $mu.name -replace '^[^ ]+: ', ''
            # Le texte de la mutation, pas sa ligne : les lignes bougent d'un commit à l'autre.
            $re = $what -replace '([\.+*?()|\[\]{}^$])', '\$1'
            $summary.Add("| $id | $($m.Name) | ``$($mu.file)`` | ``$($mu.function.function_name)`` | $kind |")
            $entries.Add("<mutant id=""$id"" module=""$($m.Name)"" verdict=""$kind"">")
            $entries.Add("fichier : ``$($mu.file)`` (ligne $($mu.span.start.line) dans les sources figées)")
            $entries.Add("fonction : ``$($mu.function.function_name)``")
            $entries.Add("mutation : $what")
            $pkg = 'runique'
        if ($mu.file -like 'runique/runique_cli/*') { $pkg = 'runique-cli' }
        $entries.Add("rejouer : ``cargo mutants -p $pkg -f $($mu.file) -F '$re'``")
            $diff = Join-Path $m.FullName "mutants.out\$($o.diff_path)"
            if (Test-Path $diff) {
                $entries.Add('')
                $entries.Add('```diff')
                Get-Content $diff -Encoding UTF8 | Select-Object -Skip 2 | ForEach-Object { $entries.Add($_) }
                $entries.Add('```')
            }
            $entries.Add('</mutant>')
            $entries.Add('')
        }
    }
    $frozenAt = if (Test-Path $frozen) { (Get-Content $frozen -Raw).Trim() } else { '?' }
    $ver = if (Test-Path $version) { (Get-Content $version -Raw).Trim() } else { '?' }
    $head = @"
# Mutants ratés de runique : $total à traiter

<contexte>
Passe cargo-mutants sur la crate ``runique`` (pas ``runique_cli`` ni ``derive_form``), features de
``.cargo/mutants.toml`` : ``all-databases``, ``test-utils``, ``admin``, plus deux passes ``big-pk`` et
``pk-uuid`` sur les fichiers qui en dépendent. Tests lancés sur SQLite, Postgres et MySQL (Docker).
Sources figées le $frozenAt ; $ver.
Un mutant **raté** est une modification du code que toute la suite de tests laisse passer : un
comportement que rien ne vérifie. Un mutant en **délai** a fait dépasser le temps limite aux tests,
le plus souvent une boucle qui ne se termine plus.
</contexte>

<tache>
Pour chaque bloc ``<mutant>`` ci-dessous, faire en sorte que la mutation soit attrapée, ou justifier
qu'elle ne peut pas l'être.
</tache>

<methode>
1. Retrouver le code par le nom de fonction et le texte de la mutation : les numéros de ligne sont
   ceux des sources figées et ont pu bouger. Si le code a disparu ou changé au point que la mutation
   n'existe plus, le noter et passer au suivant.
2. Lire les tests existants de cette fonction (``runique/tests/<module>/`` et les modules
   ``#[cfg(test)]`` du fichier) pour comprendre pourquoi aucun ne voit la différence.
3. Si le comportement muté est observable : écrire un test qui échoue avec le diff appliqué et
   passe sans. Il doit vérifier le comportement attendu, pas la forme du code.
4. Si la mutation ne change rien d'observable (mutant équivalent) : l'ajouter à ``exclude_re`` dans
   ``.cargo/mutants.toml``, précédée d'une ligne de commentaire qui dit pourquoi, comme les entrées
   déjà présentes. En cas de doute, préférer un test.
5. Si le mutant révèle un vrai bug (le code muté paraît aussi juste que l'original, ou plus), ne
   pas le masquer par un test : le signaler.
6. Vérifier avec la commande ``rejouer`` du bloc, depuis la racine du dépôt : le verdict attendu est
   ``caught``. Elle demande ``docker compose up -d --wait`` et ``runique/.env.test``.
</methode>

<conventions>
- Tests d'intégration dans ``runique/tests/<module>/``, fichiers préfixés ``test_``, déclarés dans le
  ``mod.rs`` du dossier ; helpers dans ``runique/tests/helpers/`` (server, request, assert, db).
- ``#[test]`` pour le synchrone, ``#[tokio::test]`` pour l'asynchrone ; ``#[serial]`` pour ce qui
  touche une variable d'environnement ou un état global.
- Commentaires de code en anglais, comme le reste du dépôt.
- Ne pas modifier le code de production pour tuer un mutant, sauf bug avéré (étape 5).
</conventions>

<sortie>
À la fin, un tableau : id, décision (test écrit / exclu / bug / disparu), fichier du test ou motif,
verdict de ``rejouer``. Regrouper les tests par fichier testé plutôt qu'un fichier par mutant.
</sortie>

## Index

| id | module | fichier | fonction | verdict |
|---|---|---|---|---|
"@
    $md = New-Object System.Collections.Generic.List[string]
    $md.Add($head.TrimEnd())
    foreach ($line in $summary) { $md.Add($line) }
    $md.Add('')
    $md.Add('## Mutants')
    $md.Add('')
    foreach ($line in $entries) { $md.Add($line) }
    [IO.File]::WriteAllLines($to, $md, (New-Object Text.UTF8Encoding $false))
    return $total
}

function Show-State {
    if ($Module) {
        $out = Join-Path $results "$Module\mutants.out"
        foreach ($verdict in 'missed', 'timeout') {
            Write-Host "== $verdict"
            $f = Join-Path $out "$verdict.txt"
            if (Test-Path $f) { Get-Content $f | ForEach-Object { $_ -replace ' in \d+s build.*', '' } }
        }
        return
    }
    if (Get-PassProcess) { $s = 'en cours, en arrière-plan' }
    elseif (Get-Process cargo-mutants -ErrorAction SilentlyContinue) { $s = 'en cours, dans un terminal' }
    else { $s = 'arrêtée' }
    Write-Host "passe : $s   $(Get-Date -Format 'dd/MM HH:mm')"
    $frozen = Join-Path $state 'figee-le'
    if (Test-Path $frozen) { Write-Host "sources figées le $(Get-Content $frozen -Raw)" }
    else { Write-Host 'pas de copie figée' }
    if (-not (Test-Path $results)) { return }

    function Measure-NonEmptyLines($path) {
        if (-not (Test-Path $path)) { return 0 }
        return @(Get-Content $path | Where-Object { $_.Trim() }).Count
    }
    '{0,-14}{1,11}{2,10}{3,9}{4,7}{5,12}{6,7}{7,9}' -f 'module', 'déjà jugés', 'à traiter', 'attrapés',
        'ratés', 'non compil.', 'délai', 'restent' | Write-Host
    Get-ChildItem $results -Directory | Sort-Object LastWriteTime | ForEach-Object {
        $out = Join-Path $_.FullName 'mutants.out'
        # Dossier préparé (verdicts reportés) mais module pas encore commencé.
        if (-not (Test-Path (Join-Path $out 'mutants.json'))) { return }
        $before = Measure-NonEmptyLines (Join-Path $out 'previously_caught.txt')
        $c = 'caught', 'missed', 'unviable', 'timeout' | ForEach-Object { Measure-NonEmptyLines (Join-Path $out "$_.txt") }
        try {
            # Pas par le pipeline : PowerShell 5.1 y rend le tableau JSON comme un seul objet.
            $json = ConvertFrom-Json (Get-Content (Join-Path $out 'mutants.json') -Raw)
            $todo = $json.Count
            $left = $todo - ($c | Measure-Object -Sum).Sum
        } catch { $todo = '?'; $left = '?' }
        '{0,-14}{1,11}{2,10}{3,9}{4,7}{5,12}{6,7}{7,9}' -f $_.Name, $before, $todo, $c[0], $c[1], $c[2], $c[3], $left |
            Write-Host
    }
}

# Garde une passe pour la comparer à la suivante. Les résultats restent en
# place : `--iterate` y relit ce qui était attrapé. Seuls les marqueurs
# `termine` partent, pour que chaque module soit rejugé sur la nouvelle version.
function Save-Pass {
    if (Test-Running) { Write-Host "une passe tourne : attendre qu'elle finisse"; exit 1 }
    if (-not (Test-Path $results)) { Write-Host 'aucun résultat à archiver'; exit 1 }
    $commit = 'inconnu'
    $versionFile = Join-Path $state 'version'
    if (Test-Path $versionFile) {
        $v = (Get-Content $versionFile -Raw).Trim() -split '\s+'
        if ($v.Count -ge 2) { $commit = $v[1] }
    }
    $dest = Join-Path $archives "$(Get-Date -Format 'yyyyMMdd-HHmm')-$commit"
    New-Item -ItemType Directory -Force $dest | Out-Null
    Copy-Item $results (Join-Path $dest 'resultats') -Recurse
    foreach ($f in 'version', 'figee-le', 'fin', 'rapport-rates.md', 'rapport-rates-final.md', 'analyses-portable.md') {
        $p = Join-Path $state $f
        if (Test-Path $p) { Copy-Item $p $dest }
    }
    Get-ChildItem $results -Recurse -Filter 'termine' | Remove-Item
    Remove-Item $endFile, (Join-Path $state 'rapport-ecrit') -ErrorAction SilentlyContinue
    Write-Host "passe archivée dans $dest ; modules rouverts pour la suivante"
}

# Les ratés et délais d'un dossier de résultats, sans ligne ni colonne : le code
# bouge d'une version à l'autre, la fonction et la mutation restent.
function Get-MissedSet([string]$dir) {
    $set = @{}
    Get-ChildItem $dir -Directory | ForEach-Object {
        $module = $_.Name
        foreach ($kind in 'missed', 'timeout') {
            $f = Join-Path $_.FullName "mutants.out\$kind.txt"
            if (-not (Test-Path $f)) { continue }
            # La même mutation plusieurs fois dans une fonction (trois `&&` d'une
            # condition) : numérotées dans l'ordre du fichier, #1, #2…
            $lines = Get-Content $f | Where-Object { $_.Trim() } | Sort-Object {
                if ($_ -match '^\S+?\.rs:(\d+):(\d+):') { [int]$Matches[1] * 1000 + [int]$Matches[2] } else { 0 }
            }
            foreach ($line in $lines) {
                $base = $line -replace '^(\S+?\.rs):\d+:\d+:', '$1:'
                $n = 1
                while ($set.ContainsKey("$base #$n")) { $n++ }
                $set["$base #$n"] = "$module ($kind)"
            }
        }
    }
    return $set
}

function Compare-Passes([string]$name) {
    if (-not (Test-Path $archives)) { Write-Host 'aucune archive : .claude\mutants\mutants.ps1 archiver après une passe'; exit 1 }
    if ($name) { $old = Join-Path $archives $name }
    else { $old = (Get-ChildItem $archives -Directory | Sort-Object Name | Select-Object -Last 1).FullName }
    if (-not $old -or -not (Test-Path $old)) { Write-Host "archive introuvable : $name"; exit 1 }
    $before = Get-MissedSet (Join-Path $old 'resultats')
    $now = Get-MissedSet $results
    $fixed = @($before.Keys | Where-Object { -not $now.ContainsKey($_) } | Sort-Object)
    $kept = @($before.Keys | Where-Object { $now.ContainsKey($_) } | Sort-Object)
    $new = @($now.Keys | Where-Object { -not $before.ContainsKey($_) } | Sort-Object)
    Write-Host "archive : $(Split-Path $old -Leaf)"
    Write-Host "avant $($before.Count) ratés ; maintenant $($now.Count)"
    Write-Host "corrigés (ou mutant disparu) : $($fixed.Count)  restés : $($kept.Count)  nouveaux : $($new.Count)"
    Write-Host "(un module pas encore rejugé garde ses anciens ratés : comparer après la passe entière)"
    foreach ($group in @(@('NOUVEAUX', $new, $now), @('RESTÉS', $kept, $now), @('CORRIGÉS', $fixed, $before))) {
        if ($group[1].Count -eq 0) { continue }
        Write-Host "`n== $($group[0])"
        foreach ($k in $group[1]) { Write-Host "  [$($group[2][$k])] $k" }
    }
}

# Les commandes changent de dossier : le terminal qui les lance revient au sien.
Push-Location
try {
switch ($Command) {
    'figer' {
        if (Test-Running) { Write-Host "une passe tourne : l'arrêter d'abord"; exit 1 }
        New-Item -ItemType Directory -Force $copy | Out-Null
        # /XD exclut ces noms à toute profondeur : les target\ des sous-crates aussi.
        robocopy $root $copy /MIR /NFL /NDL /NJH /NJS /NP /XD target .git .claude mutants.out mutants.out.old | Out-Null
        # robocopy : 0 à 7 = réussite.
        if ($LASTEXITCODE -ge 8) { Write-Host "robocopy a échoué (code $LASTEXITCODE)"; exit 1 }
        Get-Date -Format 'dd/MM/yyyy HH:mm' | Set-Content (Join-Path $state 'figee-le')
        # Le commit figé, pour que le rapport des ratés dise sur quel code il porte.
        $head = (git -C $root log -1 --format='%h %s') 2>$null
        $dirty = (git -C $root status --porcelain --untracked-files=no) 2>$null
        $suffix = ''
        if ($dirty) { $suffix = ' + modifications locales non commitées' }
        "commit $head$suffix" | Set-Content (Join-Path $state 'version') -Encoding UTF8
        Write-Host "sources copiées dans $copy"
    }
    'base' {
        Assert-NotBusy
        # Pas de conflit de données avec la passe, mais deux charges à la fois
        # font tomber des tests sur leurs délais.
        if (Test-Running) { Write-Host "une passe tourne : attendre qu'elle finisse ou l'arrêter"; exit 1 }
        Assert-Ready
        Set-Location $copy
        Import-EnvTest
        $features = 'runique/all-databases,runique/test-utils,runique/admin'
        foreach ($f in '', ',runique/big-pk', ',runique/pk-uuid') {
            Write-Host "== cargo test --features $features$f"
            & cargo test -p runique --features "$features$f"
            if ($LASTEXITCODE -ne 0) { Write-Host "la suite échoue ($features$f) : la passe s'arrêterait au code 4"; exit 1 }
        }
    }
    'voir' {
        Assert-NotBusy
        if (Test-Running) { Write-Host 'une passe tourne déjà'; exit 1 }
        Invoke-AllPasses
    }
    'lancer' {
        Assert-NotBusy
        if (Test-Running) { Write-Host 'une passe tourne déjà'; exit 0 }
        Assert-Ready
        Remove-Item $restarts -ErrorAction SilentlyContinue
        $id = Start-Background
        Write-Host "passe lancée (pid $id) ; journaux dans $results\<module>\run.log"
    }
    'surveiller' { Invoke-Watch }
    'archiver' { Save-Pass }
    'comparer' { Compare-Passes $Module }
    'apres-fin' {
        Get-Date -Format 'dd/MM/yyyy HH:mm' | Set-Content $nextFile
        Write-Host 'à la fin de la passe, la surveillance archivera les résultats, refigera les sources et relancera'
    }
    'surveillance-on' {
        $tr = "powershell -NoProfile -WindowStyle Hidden -ExecutionPolicy Bypass -File \`"$PSCommandPath\`" surveiller"
        schtasks /Create /F /SC MINUTE /MO 15 /TN $task /TR $tr | Out-Null
        if ($LASTEXITCODE -ne 0) { Write-Host 'création de la tâche refusée'; exit 1 }
        Write-Host "tâche $task créée : un contrôle toutes les 15 min, journal dans $watchLog"
    }
    'surveillance-off' {
        schtasks /Delete /F /TN $task | Out-Null
        Write-Host "tâche $task retirée"
    }
    'passe' { Invoke-AllPasses }
    'arreter' {
        $p = Get-PassProcess
        if ($p) {
            # /T : cargo-mutants, cargo, rustc et les binaires de test avec.
            taskkill /PID $p.Id /T /F | Out-Null
            Remove-Item $pidFile -ErrorAction SilentlyContinue
        }
        # Sans passe.pid, la surveillance ne la relance pas : l'arrêt est voulu.
        $left = Clear-MutantCopies
        if ($left) { Write-Host "$left copie(s) encore verrouillée(s) dans $tmp : relancer arreter" }
        Write-Host 'arrêtée'
    }
    'etat' { Show-State }
    'rapport' {
        $to = Join-Path $state 'rapport-rates.md'
        $n = Write-MissedReport $results $to
        Write-Host "$n mutant(s) ratés ou en délai : $to"
    }
    default { Get-Content $PSCommandPath -TotalCount 18 | Select-Object -Skip 4 }
}
} finally {
    Pop-Location
}
