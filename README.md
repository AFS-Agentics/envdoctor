<p align="center">
  <img src="cover.png" alt="envdoctor logo" width="100%">
</p>

<h1 align="center">envdoctor</h1>
<p align="center">
  <strong>Diagnose Your Dev Environment</strong>
</p>

<p align="center">
  <a href="#features">Features</a> •
  <a href="#installation">Installation</a> •
  <a href="#usage">Usage</a> •
  <a href="#commands">Commands</a> •
  <a href="#examples">Examples</a> •
  <a href="#development">Development</a> •
  <a href="#license">License</a>
</p>

<p align="center">
  <img src="https://img.shields.io/badge/language-Rust-orange.svg" alt="Rust">
  <img src="https://img.shields.io/badge/license-MIT-blue.svg" alt="MIT License">
  <img src="https://img.shields.io/badge/version-0.1.0-green.svg" alt="v0.1.0">
  <img src="https://img.shields.io/badge/platform-macOS%20|%20Linux%20|%20Windows-lightgrey.svg" alt="Cross-platform">
</p>

---

**envdoctor** is a cross-platform CLI tool that scans your development environment and produces a color-coded health report. Stop debugging environment issues and start knowing exactly what's broken and how to fix it.

One command tells you: which tools are installed, whether your PATH is sane, if SSH is set up correctly, if Docker is running, if DNS resolves, whether your environment variables are configured, and if your disk/memory/CPU are healthy.

## Features

- **🔧 Tool Scanner** — Detects installed tools (git, docker, node, python3, rustc, go, npm, cargo, gh) with version info
- **📂 PATH Audit** — Checks for duplicates, missing entries, and common directories
- **🔑 SSH Check** — Validates ~/.ssh exists, has correct permissions, keys present, agent running
- **🐳 Docker Verify** — Checks Docker CLI availability and daemon health
- **🌐 DNS Probe** — Resolves common domains (google.com, github.com, crates.io, registry.npmjs.org, pypi.org)
- **📋 Env Vars** — Validates common environment variables (HOME, SHELL, USER, PATH, PWD, LANG, TERM)
- **💻 System Health** — Reports disk space, memory usage, and CPU info
- **🎨 Beautiful Output** — Colorized terminal output with ✅/⚠️/❌ indicators
- **📊 JSON Mode** — Machine-readable output for CI pipelines
- **🔇 Silent Mode** — Exit-code-only mode for scripting
- **⚡ Single Binary** — Fast startup, zero runtime dependencies

## Installation

### From Source (requires Rust)

```bash
# Clone and build
git clone https://github.com/AFS-Agentics/envdoctor.git
cd envdoctor
cargo build --release

# The binary is at ./target/release/envdoctor
# Copy to your PATH:
cp ./target/release/envdoctor ~/.local/bin/   # or /usr/local/bin/
```

### Prerequisites

- **Rust 1.70+** — install via [rustup](https://rustup.rs/)

### Homebrew (future)

```bash
# brew tap AFS-Agentics/tap
# brew install envdoctor
```

## Usage

```
Usage: envdoctor [OPTIONS] <COMMAND>

Commands:
  check   Run environment checks (all categories, or a specific one)
  list    List available check categories
  json    Output all check results as JSON (useful for CI pipelines)
  help    Print this message or the help of the given subcommand(s)

Options:
  -v, --verbose   Enable verbose output with detailed information
  -s, --silent    Silent mode — only output the exit code (no stdout)
  -h, --help      Print help
  -V, --version   Print version
```

### Check Categories

| Category   | Description |
|------------|-------------|
| `tools`    | Installed development tools with version detection |
| `path`     | PATH sanity check (duplicates, missing entries) |
| `ssh`      | SSH key setup and agent status |
| `docker`   | Docker daemon health |
| `dns`      | DNS resolution for common domains |
| `env_vars` | Common environment variable presence |
| `system`   | Disk space, memory, and CPU info |

## Commands

### `envdoctor check`

Run all environment checks or a specific category:

```bash
# Full check (all categories)
envdoctor check

# Specific category
envdoctor check tools
envdoctor check path
envdoctor check ssh
envdoctor check docker
envdoctor check dns
envdoctor check env_vars
envdoctor check system
```

### `envdoctor list`

Show all available check categories:

```bash
envdoctor list
```

### `envdoctor json`

Output all check results as JSON for CI integration:

```bash
envdoctor json
envdoctor json | jq '.summary'
```

## Examples

### Full Environment Check

```bash
$ envdoctor check

Environment Health Report
────────────────────────────────────────────────────────────
✅ [PASS]    tools / git — git found git version 2.39.5
✅ [PASS]    tools / node — node found v22.0.0
⚠️  [WARN]   tools / docker — docker not found
✅ [PASS]    path / defined — PATH is set (12 entries)
⚠️  [WARN]   path / duplicate — 1 duplicate entries found
✅ [PASS]    ssh / dir_exists — ~/.ssh directory exists
ℹ️  [INFO]   ssh / agent — ssh-agent is running
❌ [FAIL]    docker / daemon — Docker daemon is not running
✅ [PASS]    dns / google.com — resolves to 142.250.80.46
✅ [PASS]    system / disk_space — 256.3 GB free of 512.1 GB
✅ [PASS]    system / memory — 8.2 GB used / 16.0 GB total
✅ [PASS]    system / cpu — Apple M2 Pro — 12 logical CPUs

────────────────────────────────────────────────────────────
Summary: 12 | 9 passed | 1 warnings | 1 failures | 1 info
```

### JSON Output for CI

```bash
$ envdoctor json | jq '.summary'
{
  "total": 36,
  "passed": 30,
  "warnings": 3,
  "failures": 2,
  "info": 1
}
```

### Silent Mode (Exit Code Only)

```bash
$ envdoctor --silent check
$ echo $?
1   # Non-zero if any warnings or failures
```

### Verbose Mode

```bash
$ envdoctor --verbose check system

Environment Health Report
...
✅ [PASS]    system / disk_space — 256.3 GB free of 512.1 GB on /
   │ Mount point: /
   │ Total: 512.1 GB
   │ Used: 255.8 GB
   │ Available: 256.3 GB
   │ Usage: 50%
✅ [PASS]    system / memory — 8.2 GB used / 16.0 GB total
   │ Total: 16.0 GB
   │ Used: 8.2 GB
   │ Available: 7.8 GB
✅ [PASS]    system / cpu — Apple M2 Pro — 12 logical CPUs
   │ Physical cores: 12
   │ Logical CPUs: 12
   │ Current usage: 23.5%
```

## Technical Details

| Aspect | Detail |
|--------|--------|
| **Platform** | macOS, Linux, Windows |
| **Language** | Rust (2021 edition) |
| **Dependencies** | clap (CLI), colored (output), serde + serde_json (JSON) |
| **System Info** | sysinfo crate |
| **Binary size** | ~5 MB (release, stripped) |

## Development

```bash
# Clone and build
git clone https://github.com/AFS-Agentics/envdoctor.git
cd envdoctor

# Build
cargo build

# Run tests (50+ unit & integration tests)
cargo test

# Build release binary
cargo build --release

# Run with cargo
cargo run -- --help
cargo run -- check tools
```

### Project Structure

```
envdoctor/
├── Cargo.toml
├── LICENSE
├── README.md
├── cover.png
├── src/
│   ├── main.rs              # Entry point, CLI dispatch
│   ├── cli.rs               # CLI argument parsing (clap derive)
│   ├── reporter.rs          # Terminal output + JSON formatting
│   └── checks/
│       ├── mod.rs           # Module organization, CheckResult types
│       ├── tools.rs         # Tool installation checks
│       ├── path.rs          # PATH sanity checks
│       ├── ssh.rs           # SSH setup checks
│       ├── docker.rs        # Docker daemon health checks
│       ├── dns.rs           # DNS resolution checks
│       ├── env_vars.rs      # Environment variable checks
│       └── system.rs        # Disk, memory, CPU checks
└── tests/
    └── integration.rs       # 10 integration tests
```

### Running Tests

```bash
# All tests
cargo test

# Unit tests only
cargo test --lib

# Integration tests only
cargo test --test integration

# With output
cargo test -- --nocapture
```

## Exit Codes

| Code | Meaning |
|------|---------|
| 0 | All checks passed |
| 1 | One or more warnings |
| 2 | One or more failures |

## CI/CD Integration

```bash
# GitHub Actions step
- name: Environment Health Check
  run: |
    envdoctor json > env-report.json
    if [ $? -ne 0 ]; then
      echo "Environment issues found — check env-report.json"
    fi
```

## Project Status

Active development. v0.1.0 — initial release with all core checks.

## License

MIT — see [LICENSE](LICENSE).

---

<p align="center">
  Built with ❤️ by <a href="https://github.com/AFS-Agentics">AFS Agentics</a>
</p>
