# CLI Reference

`proxy-pilot` exposes a single binary installed at `/usr/local/bin/proxy-pilot` (run `proxy-pilot --help` anytime).

## Commands

| Command | Description |
| --- | --- |
| `proxy-pilot setup` | Interactive setup wizard (planned). |
| `proxy-pilot run --config <path>` | Runs the monitoring, automatic failover, and Bale alerting daemon. |
| `proxy-pilot status --config <path>` | Shows active core, active profile, and profile/target counts. |
| `proxy-pilot add --name <n> --tag <t>` | Appends a new profile to `config.yaml` without deleting existing ones. |
| `proxy-pilot import --file <path>` | Batch-imports profiles from a text file (one per line). |
| `proxy-pilot list` | Lists all saved profiles sorted by priority. |
| `proxy-pilot remove --name <n>` | Removes a single profile by name. |
| `proxy-pilot benchmark` | Tests all profiles, ranks healthy ones by lowest ping (ms), and activates the fastest. |
| `proxy-pilot prune` | Tests all profiles, removes dead/unhealthy ones, and saves the sorted healthy list. |

## Global Flags

- `-c, --config <PATH>`: Path to `config.yaml` (default: `/etc/proxy-pilot/config.yaml`).
- `-h, --help`: Print help information.
- `-V, --version`: Print installed version.

## Exit Codes

- `0`: Success.
- `1`: Runtime, configuration, or network error.
- `2`: Invalid CLI arguments or flags (`clap`).
