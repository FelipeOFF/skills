# Felipe's Skills

A single home for all my agent skills — centralized so everything installs the same way, from one place. Built to work with **Claude Code, Codex, OpenCode, Cursor**, and every other agent supported by the open [`skills`](https://github.com/vercel-labs/skills) ecosystem.

**50 skills**, installable one by one — you only ever load what the current task needs.

## Catalog

### Writing & docs
| Skill | What it does |
| ----- | ------------ |
| [`ux-writing`](./skills/ux-writing/) | Judgment rules for user-facing text, docs, error messages, and CLI output. |

### Business & product
| Skill | What it does |
| ----- | ------------ |
| [`groom-me`](./skills/groom-me/) | A **non-technical grooming interview** that confirms intended behavior *before* any business-rule change. |
| [`meta-ads-playbook`](./skills/meta-ads-playbook/) | Plan, create, audit and review Meta ads for any product, following how Meta delivery works today (creative-led targeting, Conversions API, Advantage+). Sets up measurement for a new product before the first ad. |

### HTML artifacts
| Skill | What it does |
| ----- | ------------ |
| [`html`](./skills/html/) | Create self-contained single-file HTML artifacts — reports, explainers, landing pages, presentations, tools. |
| [`design-artifact`](./skills/design-artifact/) | Design principles and creative direction for HTML artifacts — palette, type pairing, layout, theming. |
| [`html-wireframe`](./skills/html-wireframe/) | Low-fidelity HTML wireframes that test information hierarchy, content, navigation, and responsive structure. |
| [`html-prototype`](./skills/html-prototype/) | Polished, responsive HTML mockups and interactive prototypes. |
| [`html-plan`](./skills/html-plan/) | Clear, self-contained HTML plans that preserve source material while improving hierarchy and reviewability. |
| [`html-diagram`](./skills/html-diagram/) | HTML diagrams whose layout, notation, and interaction clarify relationships, sequence, topology, or state. |

### Visuals
| Skill | What it does |
| ----- | ------------ |
| [`show-me`](./skills/show-me/) | Understand topics visually with concise diagrams, code-shape sketches, and focused HTML artifacts. |

### Frontend & design
| Skill | What it does |
| ----- | ------------ |
| [`ant-design`](./skills/ant-design/) | Build consistent React UIs with Ant Design (antd) — layout, forms, tables, theming. |
| [`design-advisor`](./skills/design-advisor/) | Industry-specific UI/UX recommendations (550+ rules, palettes, font pairings) before you build. |
| [`frontend-project-style`](./skills/frontend-project-style/) | A configurable design system and style guide for any frontend project. |

### Design & motion
| Skill | What it does |
| ----- | ------------ |
| [`emil-design-eng`](./skills/emil-design-eng/) | Emil Kowalski's philosophy on UI polish, component design, and the invisible details that make software feel great. |
| [`review-animations`](./skills/review-animations/) | Review animation and motion code against a high craft bar. |
| [`improve-animations`](./skills/improve-animations/) | Survey a codebase's animation code and produce a prioritized audit with implementation plans. |
| [`animation-vocabulary`](./skills/animation-vocabulary/) | Reverse-lookup glossary that turns vague animation descriptions into exact terms. |
| [`apple-design`](./skills/apple-design/) | Apple's approach to interface design and fluid, physical motion, translated for the web. |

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

### Automation & infra
| Skill | What it does |
| ----- | ------------ |
| [`obscura`](./skills/obscura/) | Web scraping, headless browser automation, and E2E tests from your agent. |
| [`stripe-cli`](./skills/stripe-cli/) | Stripe CLI for local dev — webhook testing, fixture events, API inspection, sandbox resources. |
| [`cofre`](./skills/cofre/) | Let agents read and write 1Password secrets without fingerprint prompts, through one Service Account whose token lives in the macOS Keychain. Start with `/cofre setup` after installing. Can also sign git commits over SSH with a key from a vault, without a fingerprint prompt. |

### sleepwell — autonomous overnight loop
Eight skills that work together to run an autonomous, self-correcting loop while you sleep.

| Skill | What it does |
| ----- | ------------ |
| [`sleepwell-loop`](./skills/sleepwell-loop/) | Start or continue the autonomous sleepwell loop. |
| [`sleepwell-modes`](./skills/sleepwell-modes/) | The four operation modes — tidy, refine, build, radical. |
| [`sleepwell-evaluator`](./skills/sleepwell-evaluator/) | Heuristically evaluate each iteration and course-correct. |
| [`sleepwell-meta`](./skills/sleepwell-meta/) | Calibrate a run from previous runs during bootstrap. |
| [`sleepwell-profile`](./skills/sleepwell-profile/) | Extract and update the user's voice profile from runtime transcripts. |
| [`sleepwell-team`](./skills/sleepwell-team/) | Multi-agent PR workflow — implement → PR → review → fix → CI → merge. |
| [`sleepwell-ci-monitor`](./skills/sleepwell-ci-monitor/) | Check CI status on each wake and persist a sentinel. |
| [`sleepwell-telemetry`](./skills/sleepwell-telemetry/) | Collect tokens and cost with multi-LLM detection. |

### Specgate: typed decisions for spec-driven delivery

11 skills that take a scope from grill through research, spec and tickets to draft pull requests. They run on the Specgate client (`pipx install git+https://github.com/FelipeOFF/specgate.git`) and an MCP host, and carry no server, provider or key. Each one is byte-identical to the copy the client ships.

Use one channel per skills folder. With the client, install these skills through `specgate install`, not from here: it writes the ownership marker that `specgate update` and `specgate uninstall` need, and it refuses a folder it did not write (`Destination skill <name> is not plugin-managed`), so remove copies from here before it runs. A later `skills add` over a folder the client wrote erases that marker. Install from here only when `specgate install` does not manage the folder, and install a copy with `--copy`: by default `skills` links each harness folder to `~/.agents/skills`, and the client's routing rejects a skill that resolves outside its harness folder (Claude Code), so it would select none. A copy counts as a public Specgate skill only while it is byte-identical to the skill of the installed client; edit it, or update one side alone, and a person has to choose it again.

`to-spec-jev` and `to-tickets-jev` load the `to-spec` and `to-tickets` skills, which come from another source and are not in this set. Without a manifest the client keeps them in review until a person picks them, so `specgate flow` reaches draft pull requests only after that choice.

Install one skill by name, with a space after `--skill` (`--skill=<skill-name>` installs the whole hub), or the whole set:

```bash
npx skills add FelipeOFF/skills --skill <skill-name> --copy
npx skills add FelipeOFF/skills --skill specgate triage-jev deliver-with-jev grill-with-jev research-with-jev research-filter-jev to-spec-jev to-tickets-jev implement-spec-jev verify-spec-jev iterate-with-jev --copy
```

| Skill | What it does |
| ----- | ------------ |
| [`specgate`](./skills/specgate/) | Typed Jev decisions for software work: context, verdicts, screening and skill routing. |
| [`triage-jev`](./skills/triage-jev/) | Move tracker issues through triage states; labels change only after the maintainer confirms. |
| [`deliver-with-jev`](./skills/deliver-with-jev/) | Take one delivery from grill to draft pull requests in one invocation, phase by phase, resuming from the host's state. |
| [`grill-with-jev`](./skills/grill-with-jev/) | Grill the scope with the person through Matt Pocock's grill-with-docs and record the decisions for the spec; Jev takes no part. |
| [`research-with-jev`](./skills/research-with-jev/) | Collect evidence for one knowledge gap from authorized sources, after Jev picks the topic. |
| [`research-filter-jev`](./skills/research-filter-jev/) | Filter a research packet into relevant, contradictory, rejected and repeated evidence. |
| [`to-spec-jev`](./skills/to-spec-jev/) | Turn a finished grill into a researched, verified spec, with one consolidated review. |
| [`to-tickets-jev`](./skills/to-tickets-jev/) | Turn an approved spec into a validated graph of vertical tickets across repositories. |
| [`implement-spec-jev`](./skills/implement-spec-jev/) | Implement the unlocked ticket frontier in worktrees and stop at validated draft pull requests. |
| [`verify-spec-jev`](./skills/verify-spec-jev/) | Judge a ticket's acceptance criteria against worktree evidence before the draft pull request. |
| [`iterate-with-jev`](./skills/iterate-with-jev/) | Judge a maintainer `/iterate` comment on an agent pull request before any edit or push. |

## Install

Everything installs through the [`skills`](https://github.com/vercel-labs/skills) CLI via `npx` — no clone, no global setup required.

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
