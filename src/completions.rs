//! Zero-dependency shell completion scripts for the ostensible CLI.

/// Return the static completion script for the named shell.
pub fn script(shell: &str) -> Option<&'static str> {
    match shell {
        "bash" => Some(BASH),
        "zsh" => Some(ZSH),
        "fish" => Some(FISH),
        "powershell" => Some(POWERSHELL),
        _ => None,
    }
}

const BASH: &str = r#"# bash completion for ostensible
_ostensible() {
    local cur prev line eq_prefix
    COMPREPLY=()
    eq_prefix=""
    cur="${COMP_WORDS[COMP_CWORD]}"
    if [ "$COMP_CWORD" -gt 0 ]; then
        prev="${COMP_WORDS[COMP_CWORD-1]}"
    else
        prev=""
    fi
    if [[ "$cur" == "=" && "$COMP_CWORD" -ge 1 ]]; then
        prev="${COMP_WORDS[COMP_CWORD-1]}"
        cur=""
    elif [[ "$prev" == "=" && "$COMP_CWORD" -ge 2 ]]; then
        prev="${COMP_WORDS[COMP_CWORD-2]}"
    elif [[ "$cur" == --*=* ]]; then
        prev="${cur%%=*}"
        eq_prefix="${prev}="
        cur="${cur#*=}"
    fi
    case "$prev" in
        --python|--file)
            while IFS= read -r line; do COMPREPLY+=("${eq_prefix}${line}"); done < <(compgen -f -- "$cur")
            compopt -o filenames 2>/dev/null || true
            return 0
            ;;
        --timeout|--budget|--jobs|--changed|--pytest-arg)
            return 0
            ;;
        --completions)
            while IFS= read -r line; do COMPREPLY+=("${eq_prefix}${line}"); done < <(compgen -W "bash zsh fish powershell" -- "$cur")
            return 0
            ;;
        --format)
            while IFS= read -r line; do COMPREPLY+=("${eq_prefix}${line}"); done < <(compgen -W "text json sarif" -- "$cur")
            return 0
            ;;
    esac
    if [[ "$cur" == -* ]]; then
        COMPREPLY=( $(compgen -W "--help --json --format --static-only --timeout --budget --python --changed --file --pytest-arg --check --version --jobs --completions" -- "$cur") )
        return 0
    fi
    while IFS= read -r line; do COMPREPLY+=("$line"); done < <(compgen -d -- "$cur")
    compopt -o filenames 2>/dev/null || true
    return 0
}
complete -F _ostensible ostensible
"#;

const ZSH: &str = r#"#compdef ostensible

_ostensible() {
    _arguments \
        '(-h --help)'{-h,--help}'[show help and exit]' \
        '(-V --version)'{-V,--version}'[print the version and exit]' \
        '--json[print the report as JSON instead of text]' \
        '--format=[output format]:format:(text json sarif)' \
        '--static-only[run only the pure-Rust static tautology scan with no pytest execution]' \
        '--timeout=[timeout in seconds per test file run]:seconds:' \
        '--budget=[total wall-clock budget in seconds across the run]:seconds:' \
        '--python=[interpreter path that runs pytest]:interpreter:_files' \
        '--changed=[judge only test files changed against git base ref]:base:' \
        '*--file=[judge only the named test file]:test_file:_files' \
        '*--pytest-arg=[forward an extra argument to pytest]:arg:' \
        '--check[exit 1 on static findings or decorative candidates]' \
        '--jobs=[worker thread count for analysis runs]:workers:' \
        '--completions=[print a shell completion script and exit]:shell:(bash zsh fish powershell)' \
        ':project directory:_files -/'
}

_ostensible "$@"
"#;

const FISH: &str = r#"complete -c ostensible -s h -l help -d "show help and exit"
complete -c ostensible -s V -l version -d "print the version and exit"
complete -c ostensible -l json -d "print the report as JSON instead of text"
complete -c ostensible -l format -x -a "text json sarif" -d "output format"
complete -c ostensible -l static-only -d "run only the pure-Rust static tautology scan with no pytest execution"
complete -c ostensible -l timeout -x -d "timeout in seconds per test file run"
complete -c ostensible -l budget -x -d "total wall-clock budget in seconds"
complete -c ostensible -l python -r -d "interpreter path that runs pytest"
complete -c ostensible -l changed -x -d "judge only test files changed against git base"
complete -c ostensible -l file -r -d "judge only the named test file"
complete -c ostensible -l pytest-arg -x -d "forward an extra argument to pytest"
complete -c ostensible -l check -d "exit 1 on static findings or decorative candidates"
complete -c ostensible -l jobs -x -d "worker thread count for analysis runs"
complete -c ostensible -l completions -x -a "bash zsh fish powershell" -d "print a shell completion script and exit"
"#;

const POWERSHELL: &str = r#"Register-ArgumentCompleter -CommandName ostensible -ScriptBlock {
    param($wordToComplete, $commandAst, $cursorPosition)
    $flags = @(
        '--help',
        '--json',
        '--format',
        '--static-only',
        '--timeout',
        '--budget',
        '--python',
        '--changed',
        '--file',
        '--pytest-arg',
        '--check',
        '--version',
        '--jobs',
        '--completions'
    )
    $previous = $commandAst.CommandElements |
        Select-Object -Skip 1 |
        Where-Object { $_.Extent.EndOffset -lt $cursorPosition } |
        Select-Object -Last 1
    if ($previous -and $previous.Extent.Text -eq '--completions') {
        'bash', 'zsh', 'fish', 'powershell' |
            Where-Object { $_ -like "$wordToComplete*" } |
            ForEach-Object {
                [System.Management.Automation.CompletionResult]::new($_, $_, 'ParameterValue', $_)
            }
        return
    }
    if ($previous -and $previous.Extent.Text -eq '--format') {
        'text', 'json', 'sarif' |
            Where-Object { $_ -like "$wordToComplete*" } |
            ForEach-Object {
                [System.Management.Automation.CompletionResult]::new($_, $_, 'ParameterValue', $_)
            }
        return
    }
    if ($previous -and ($previous.Extent.Text -eq '--python' -or $previous.Extent.Text -eq '--file')) {
        Get-ChildItem -Path "$wordToComplete*" -ErrorAction SilentlyContinue |
            ForEach-Object {
                $val = if ($_.FullName -match "[\s']") { "'" + ($_.FullName -replace "'", "''") + "'" } else { $_.FullName }
                [System.Management.Automation.CompletionResult]::new($val, $_.Name, 'ParameterValue', $_.FullName)
            }
        return
    }
    if ($wordToComplete -like '-*') {
        $flags |
            Where-Object { $_ -like "$wordToComplete*" } |
            ForEach-Object {
                [System.Management.Automation.CompletionResult]::new($_, $_, 'ParameterName', $_)
            }
        return
    }
    Get-ChildItem -Directory -Path "$wordToComplete*" -ErrorAction SilentlyContinue |
        ForEach-Object {
            $val = if ($_.FullName -match "[\s']") { "'" + ($_.FullName -replace "'", "''") + "'" } else { $_.FullName }
            [System.Management.Automation.CompletionResult]::new($val, $_.Name, 'ParameterValue', $_.FullName)
        }
}
"#;
