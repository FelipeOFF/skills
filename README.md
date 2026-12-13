# Felipe's Skills

A single home for all my agent skills — centralized so everything installs the same way, from one place. Built to work with **Claude Code, Codex, OpenCode, Cursor**, and every other agent supported by the open [`skills`](https://github.com/vercel-labs/skills) ecosystem.

**19 skills**, installable one by one — you only ever load what the current task needs.

## Catalog

### Business & product
| Skill | What it does |
| ----- | ------------ |
| [`groom-me`](./skills/groom-me/) | A **non-technical grooming interview** that confirms intended behavior *before* any business-rule change. |
| [`meta-ads-playbook`](./skills/meta-ads-playbook/) | Plan, create, audit and review Meta ads for any product, following how Meta delivery works today (creative-led targeting, Conversions API, Advantage+). Sets up measurement for a new product before the first ad. |

### Frontend & design
| Skill | What it does |
| ----- | ------------ |
| [`ant-design`](./skills/ant-design/) | Build consistent React UIs with Ant Design (antd) — layout, forms, tables, theming. |
| [`design-advisor`](./skills/design-advisor/) | Industry-specific UI/UX recommendations (550+ rules, palettes, font pairings) before you build. |
| [`frontend-project-style`](./skills/frontend-project-style/) | A configurable design system and style guide for any frontend project. |

### Flutter
| Skill | What it does |
| ----- | ------------ |
| [`absolute-flutter`](./skills/absolute-flutter/) | Scaffold and refactor Flutter apps into a layered clean architecture (rx_notifier MVVM, use cases, dio, get_it, drift, go_router). |

### Code quality & review
| Skill | What it does |
| ----- | ------------ |
| [`n-plus-one-guard`](./skills/n-plus-one-guard/) | Detect and prevent N+1 queries and redundant calls within the same request. |
| [`race-condition-guard`](./skills/race-condition-guard/) | Catch and prevent race conditions in concurrent code (TOCTOU, lost update, double-submit). |
| [`dart-code-linter`](./skills/dart-code-linter/) | Find and auto-fix Dart/Flutter code-quality issues with `dart_code_linter` (DCL). |
| [`sonarqube-analyzer`](./skills/sonarqube-analyzer/) | Analyze a self-hosted SonarQube, fetch issues, and suggest automated fixes. |
| [`pr-autopilot`](./skills/pr-autopilot/) | Orchestrate the full PR lifecycle — creation, multi-agent review, fixes, CI polling, auto-merge, and opt-in `--cascade` stacked forests. |
| [`cascade-flow`](./skills/cascade-flow/) | Stacked-PR discipline: branch off the previous PR's head, keep diffs reviewable, merge bottom-up, render the live chain. |

### Docs & planning
| Skill | What it does |
| ----- | ------------ |
| [`render-plans-to-html`](./skills/render-plans-to-html/) | Render Markdown plans, specs, and reviews into one self-contained interactive HTML dashboard. |
| [`timeline-generator`](./skills/timeline-generator/) | Build and maintain a live drag-and-drop Gantt HTML timeline from any task source (Jira, Linear, GSD, plain text). |
| [`md-to-pdf`](./skills/md-to-pdf/) | Convert Markdown files to styled PDF with theme support. |

### AI agents
| Skill | What it does |
| ----- | ------------ |
| [`jev-compaction`](./skills/jev-compaction/) | Compact an agent's transcript with TypeSafe's Jev: old tool calls it says no longer matter are dropped and long results truncated, everything else stays verbatim. Anthropic Messages, OpenAI Chat Completions or native format, as a CLI (`jev-compact`), a Rust library, or a **Claude Code plugin** that replaces the summary of `/compact` and auto-compaction. A Rust port of fast-jev-compaction. |

### Automation & infra
| Skill | What it does |
| ----- | ------------ |
| [`obscura`](./skills/obscura/) | Web scraping, headless browser automation, and E2E tests from your agent. |
| [`stripe-cli`](./skills/stripe-cli/) | Stripe CLI for local dev — webhook testing, fixture events, API inspection, sandbox resources. |
| [`cofre`](./skills/cofre/) | Let agents read and write 1Password secrets without fingerprint prompts, through one Service Account whose token lives in the macOS Keychain. Start with `/cofre setup` after installing. Can also sign git commits over SSH with a key from a vault, without a fingerprint prompt. |

## Install

There are two ways in, depending on what you need:

| What | Where it works | How |
|---|---|---|
| **Skill** | Any agent: Claude Code, Codex, Cursor, OpenCode and the rest of the [`skills`](https://github.com/vercel-labs/skills) ecosystem | `npx skills add`, from a terminal |
| **Claude Code plugin** | Claude Code only. Plugins add hooks a skill cannot, like replacing how a session compacts | `/plugin` inside Claude Code, or `claude plugin` from a terminal |

A plugin from this repo also carries its skill, so in Claude Code you install one or the other, not both.

### Skills, in any agent

Run these in a terminal. No clone and no global setup required.

```bash
# See every skill in this repo first
npx skills add FelipeOFF/skills --list

# Install one by name
npx skills add FelipeOFF/skills --skill <skill-name>
```

More ways to install:

```bash
# Globally, so it's available in every project
npx skills add FelipeOFF/skills --skill <skill-name> --global

# Only on specific agents, non-interactively
npx skills add FelipeOFF/skills --skill <skill-name> -a claude-code -a codex -y

# Update or remove later
npx skills update <skill-name>
npx skills remove <skill-name>
```

### Claude Code plugins

This repo is also a Claude Code plugin marketplace, `felipeoff-skills` (`.claude-plugin/marketplace.json`). Plugins in it:

| Plugin | What it does |
| ------ | ------------ |
| [`jev-compaction`](./skills/jev-compaction/README.md#no-claude-code) | Replaces the summary of `/compact` and auto-compaction with Jev compaction. Needs `CLAUDE_CODE_ENABLE_FUNCTION_HOOKS=1`, Rust and a TypeSafe key. |

Inside Claude Code, with a session open, type at the prompt:

```text
/plugin marketplace add FelipeOFF/skills
/plugin install jev-compaction@felipeoff-skills
/reload-plugins
```

`/reload-plugins` turns the plugin on in the open session. `/plugin` with no argument opens the plugin screen, where the Installed tab lists what is installed.

Outside Claude Code, from a terminal (applies from the next session):

```bash
claude plugin marketplace add FelipeOFF/skills
claude plugin install jev-compaction@felipeoff-skills

# Update or remove later (restart Claude Code to apply)
claude plugin marketplace update felipeoff-skills
claude plugin update jev-compaction@felipeoff-skills
claude plugin uninstall jev-compaction@felipeoff-skills
```

Each plugin's own README covers its requirements and options.

Each skill's own folder (linked in the catalog) carries its detailed write-up, bundled scripts, and skill-specific examples.

## Repository structure

```
skills/
  <skill-name>/
    SKILL.md     # the skill itself — frontmatter (name + description) + instructions
    README.md    # detailed docs for that skill (optional, for GitHub browsing)
    ...          # any bundled scripts, references, or assets the skill needs
```

Adding a new skill is just a new folder under `skills/` with a `SKILL.md`. The `npx skills` CLI discovers it automatically by its `name` — no index or registry to maintain.

## License & credits

MIT — see [LICENSE](./LICENSE). Individual skills credit their origins on their own page (for example, [`groom-me`](./skills/groom-me/) derives from Matt Pocock's `grilling` / `grill-me`). The `sonarqube-analyzer` and `md-to-pdf` skills were originally built for OpenClaw and adapted to the shared `skills` format here.
