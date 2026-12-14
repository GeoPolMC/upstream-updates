# Upstream Updates

A lightweight Minecraft plugin release monitor written in Rust, with Discord notifications and minimal resource usage.

## Features

- Modrinth, GitHub, and SpigotMC support.
- Discord webhooks with optional role mentions.
- Minecraft version and loader filtering.
- Persistent JSON storage.
- Docker support.

## Setup

Copy the example configuration files:

```bash
cp plugins.example.json plugins.json
cp .env.example .env
```

Configure the plugins you want to monitor in `plugins.json`.

Create a Discord webhook under **Server Settings > Integrations > Webhooks** and configure `.env`:

```dotenv
DISCORD_WEBHOOK_URL=your_webhook_url
DISCORD_ROLE_ID=
GITHUB_TOKEN=
```

The role ID and GitHub token are optional.

## Usage

```bash
docker compose build
docker compose run --rm upstream-updates --dry-run
docker compose run --rm upstream-updates
```

The first run silently records existing releases. Subsequent runs notify Discord of new releases.

Use the included systemd timer in `deploy/` to schedule hourly checks.

## Performance

Initial Linux benchmarks monitoring three plugins:

| Metric | Result |
|---|---:|
| Executable size | 2.35 MiB |
| Peak memory | 5.69 MiB |
| Execution time | 210 ms |
| Idle application memory | 0 MiB |

## Development

```bash
cargo test --locked
cargo build --locked --release
```