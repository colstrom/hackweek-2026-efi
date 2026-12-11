# ADR 0001: No Generic EFI Framework

- Status: Accepted

## Context

`hackweek-2026-efi` proved `aarch64-unknown-uefi` boot, GOP blitting, cycle-counter pacing, NVRAM storage, and USB tablet polling. Building `sg1000-efi` creates a second consumer, which makes it tempting to build a general UEFI application framework.

## Decision

Extract only two narrow crates—`fb-ui` (no `alloc`) and `efi-shell` (`alloc`)—and move code into them only when both apps use it.

Keep main loops, input bindings, ROM/file policy, and boot-timeout changes in each application.

## Consequences

- Good: `fb-ui` and `sg1000-core` stay testable on `aarch64-apple-darwin` without firmware assumptions.
- Good: Neither app inherits lifecycle or input abstractions built for the other.
- Trade-off: Small pieces of glue code stay duplicated between apps. That is cheaper than maintaining the wrong abstraction.
