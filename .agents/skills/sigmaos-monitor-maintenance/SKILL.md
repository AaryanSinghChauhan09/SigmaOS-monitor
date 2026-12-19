---
name: sigmaos-monitor-maintenance
description: "Maintain SigmaOS-monitor (system): SigmaOS display monitor configuration and management"
---

# SigmaOS-monitor Maintenance & Parity Skill

Use this skill whenever modifying `SigmaOS-monitor` code, manifests, tests, or documentation.

## 1. Current Component Status (Observed)

- **Component:** `SigmaOS-monitor` · **Version:** `0.1.0` · **Category:** `system` · **Maturity:** `Implemented`
- **Primary Language:** `Rust` · **Source Files:** 5 (1198 non-empty LOC) · **Dedicated Test Files:** 1
- **Rust Safety Guard (`#![forbid(unsafe_code)]`):** Yes
- **Provides:** `component`
- **Depends On:** None declared
- **Test Evidence:** Compiles and passes AAA unit tests
- **Next Milestone:** Hardware and runtime integration

## 2. Source of Truth

- `COMPONENT.toml`: component contract (`provides`, `depends_on`), version, and maturity.
- `STATUS.md` & `wiki/`: current working status, connections, and dated roadmap.
- `tools-sigmaos.sh`: fleet interconnect hook.
- Key source files: `src/lib.rs`, `src/main.rs`, `src/monitor/mod.rs`, `src/monitor/system_monitor.zig`, `src/sigmamonitor.rs`, `src/sysmon_framework.rs`

## 3. Domain Rules & Open-Source OS Parity (Desktop Environment, Wayland, Display & Theming)

- **Competitor Parity Benchmarks (Internal Reference Only):** Omarchy Hyprland UX, Sway/River, KDE Plasma, Linux Mint Cinnamon, GTK/Qt/Kvantum theming, greetd/SDDM.
- **SigmaOS Core Mandates:**
  - **No Demo & No Stub:** ship real, tested code; never leave `todo!()` or dummy outputs.
  - **SigmaOS Identity Only:** never leak upstream/external project names into shipped code, comments, or UI. Maintain `GPL-3.0-or-later`.
  - **SOLID, GRASP & Systems Discipline:** Single Responsibility, Interface Segregation, Separation of Mechanism & Policy, Fail-Fast, Secure Defaults, DRY/KISS/YAGNI.
  - **Git & Security Hygiene:** single `main` branch (feature branches only for isolated tests, merged after passing), zero hardcoded secrets, no stale tags/releases.
- **Domain-Specific Rules:**
  - Keep themes, keybindings, bars, and menus declarative and swappable without hardcoding user home paths.
  - Separate compositor/window-manager policy from rendering/IPC mechanism.
  - Ensure accessible defaults, keyboard-first navigation, and clean HiDPI/multi-monitor handling.
  - Avoid external network/CDN fetches for fonts, icons, or theme assets.

## 4. Known Gaps & Competitor Parity Checklist

- [ ] Verify config schema validation and theme-swap dry-run tests.
- [ ] Ensure GTK/Qt/icon/font/cursor parity across SigmaOS distro personas.

## 5. Mandatory Verification Gate

Run these checks before committing or marking any change done (never report a check as passing unless run on the final tree):

```sh
cargo fmt --all -- --check
cargo clippy --all-targets --all-features -- -D warnings
cargo build
cargo test
```

When `[contract]` (`provides` or `depends_on`) changes, also run `make verify` in `SigmaOS`.
