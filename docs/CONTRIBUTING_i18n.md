# CONTRIBUTING — i18n

Thanks for helping localize Clash Mini. This guide reflects the current single-track architecture: the React frontend JSON bundles under `src/locales/` are the sole translation resource source of truth.

## Quick workflow

- Update the language folder under `src/locales/<lang>/`; use `src/locales/en/` as the canonical reference for keys and intent (the CLI baseline defaults to `zh`).
- Run `pnpm i18n:format` to align key structure/order across all frontend JSON bundles and `pnpm i18n:types` to refresh generated TypeScript typings.
- Preview UI changes with `pnpm dev` (desktop shell) or `pnpm web:dev` (web only).
- Keep PRs focused and add screenshots whenever layout could be affected by text length.

## Frontend locale structure

Each locale folder mirrors the namespaces under `src/locales/en/`:

```
src/locales/
  en/
    connections.json
    home.json
    shared.json
    ...
    index.ts
  zh/
    ...
```

- JSON files map to namespaces (for example `home.json` → `home.*`). Keep keys scoped to the file they belong to.
- `shared.json` stores reusable vocabulary (buttons, validations, etc.); feature-specific wording should live in the relevant namespace.
- `index.ts` re-exports a `resources` object that aggregates the namespace JSON files. When adding or removing namespaces, mirror the pattern from `src/locales/en/index.ts`.
- Frontend bundles are lazy-loaded by `src/services/i18n.ts`. Only languages listed in `supportedLanguages` are fetched at runtime, so append new codes there when you add a locale.

## Tooling for i18n contributors

- `pnpm i18n:format` → `node scripts/cleanup-unused-i18n.mjs --align --apply`. It aligns key ordering, removes unused entries, and keeps all frontend JSON locales in lock-step with the baseline locale.
- `pnpm i18n:check` performs a dry-run audit of frontend keys against TS/TSX/JS/JSON usage under `src/`.
- `pnpm i18n:types` regenerates `src/types/generated/i18n-keys.ts` and `src/types/generated/i18n-resources.ts`, ensuring TypeScript catches invalid key usage.
- For dynamic keys that the analyzer cannot statically detect, add explicit references in code or update the script whitelist to avoid false positives.

## Backend (Tauri) localization

Clash Mini does **not** maintain backend YAML translation bundles or depend on `rust-i18n`.

- `crates/clash-verge-i18n` only normalizes system locale codes (`SUPPORTED_LOCALES` and `system_language()`) for initial language selection.
- The two native Win32 UI surfaces that need localized text before/outside the WebView maintain compact 13-language match tables directly in Rust source:
  - Tray balloon notifications: `src-tauri/src/core/tray/mod.rs`
  - Deep-link subscription import confirmation dialog: `src-tauri/src/utils/resolve/scheme.rs`
- If you update copy for either surface, update the matching language arms and unit tests directly in those Rust files.

## Adding a new language

1. Duplicate `src/locales/en/` into `src/locales/<new-lang>/` and translate the JSON files while preserving key structure.
2. Update the locale’s `index.ts` to import every namespace. Matching the English file is the easiest way to avoid missing exports.
3. Append the language code to `supportedLanguages` in `src/services/i18n.ts` and `SUPPORTED_LOCALES` in `crates/clash-verge-i18n/src/lib.rs`.
4. Add matching language arms to the native Win32 copy tables in `src-tauri/src/core/tray/mod.rs` and `src-tauri/src/utils/resolve/scheme.rs` if applicable.
5. Run `pnpm i18n:format`, `pnpm i18n:types`, and `pnpm i18n:check` to confirm structure.

## Authoring guidelines

- **Reuse shared vocabulary** before introducing new phrases—check `shared.json` for common actions, statuses, and labels.
- **Prefer semantic keys** (`systemProxy`, `updateInterval`, `autoRefresh`) over positional ones (`item1`, `dialogTitle2`).
- **Document placeholders** using `{{placeholder}}` and ensure components supply the required values.
- **Group keys by UI responsibility** inside each namespace (`page`, `sections`, `forms`, `actions`, `tooltips`, `notifications`, `errors`, `tables`, `statuses`, etc.).
- **Keep strings concise** to avoid layout issues. If a translation needs more context, leave a PR note so reviewers can verify the UI.

## Testing & QA

- Launch the desktop shell with `pnpm dev` (or `pnpm web:dev`) and navigate through the affected views to confirm translations load and layouts behave.
- Run `pnpm test` if you touched code that consumes translations or adjusts formatting logic.
- For backend native dialog/balloon changes, run `cargo test -p clash-verge-i18n` and the relevant Rust unit tests via `pnpm cargo-test`.
- Note any remaining untranslated sections or layout concerns in your PR description so maintainers can follow up.

## Feedback & support

- File an issue for missing context, tooling bugs, or localization gaps so we can track them.
- PRs that touch UI should include screenshots or GIFs whenever text length may affect layout.
- Mention the commands you ran (formatting, type generation, tests) in the PR checklist. If you need extra context or review help, request it via a PR comment.
