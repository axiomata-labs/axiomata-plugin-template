# A plugin for Hauch or Glut

A template for a plugin of [Hauch](https://github.com/axiomata-labs) or [Glut](https://glut-ai.com) — and later of
Lirvel and the Studio: a WebAssembly component, written in Rust or in JavaScript, that the app fetches from a release
of your repository and runs in a sandbox. Press **Use this template** on GitHub, or copy the folder.

The top of the template is a plugin for Hauch: it replaces "hallo Welt" in everything Hauch recognises with what you
typed on its page. A plugin for Glut is in [`glut/`](#a-plugin-for-glut) — for one, keep that folder and delete
`plugin.base.json`, `rust/`, `js/` and `wit/` at the top.

## Choose a language

- **Rust:** `rust/src/lib.rs`. Needs the target `wasm32-wasip2` (`rustup target add wasm32-wasip2`). The smallest and
  fastest plugins (~80 KB).
- **JavaScript:** `js/plugin.js`, built with [componentize-qjs](https://github.com/andreiltd/componentize-qjs)
  (`cargo install componentize-qjs-cli --locked`): QuickJS inside the component, ~1.4 MB. For TypeScript, compile to
  `js/plugin.js` first (`npx esbuild plugin.ts --format=esm --outfile=js/plugin.js`).

Delete the folder you do not use: `scripts/release.sh` and the workflow build Rust when `rust/` is there and
JavaScript otherwise.

## Describe it

`plugin.base.json` is the manifest without its version and checksum, which the release adds:

| Field | |
|---|---|
| `id` | 1–40 characters of `a-z`, `0-9`, `-`; its folder in Hauch is named after it |
| `name`, `description`, `author` | what Hauch shows (at most 60, 500, 100 characters); the name of none of Hauch's own pages |
| `app`, `interface` | `hauch`, and the version of Hauch's interface you built against (`0.1.0`) |
| `rights` | what it may reach; it gets nothing else, and the user may take each back |
| `provides` | the hooks it answers; Hauch calls no other |
| `places` | where Hauch shows its page besides the page "Plugins": `sidebar`, an entry of its own in the navigation |
| `icon` | its sign there, one of Hauch's: `blocks`, `book-open`, `file-text`, `captions`, `scroll-text`, `notebook-pen`, `bookmark`, `tag`, `star`, `heart`, `bell`, `calendar`, `clock`, `folder`, `globe`, `image`, `music`, `pen-line`, `quote`, `message-square`, `palette`, `chart-column`, `timer`, `list`, `list-checks`, `type`, `wand-sparkles`, `sparkles`, `headphones`, `radio`, `speech`, `spell-check`, `whole-word`, `text-quote`, `lightbulb`, `map` ([Lucide](https://lucide.dev) names) |
| `memory_mib` | if it needs more than 64 MiB (at most 512) |

Rights: `storage` — a folder of the plugin's own (keys of `a-z0-9._-`, at most 1 MiB a value, 16 MiB in all). Without
it, every storage call returns an error. More rights (network to named hosts, files in named folders) come with
later versions of the interface.

Hooks of Hauch: `filter-recognised(text, language) -> option<string>` — every text Hauch recognises, before it shows
it; return the text changed, or none to leave it.

Places are shown to the user like rights, who may refuse each; an update that wants a new one asks again. A plugin
never draws itself there either: its page is the same blocks, drawn by Hauch.

## What a plugin can do

The interface is in `wit/`: `hauch.wit` (Hauch's hooks) and `deps/axiomata-plugin/plugin.wit` (what every plugin of
every app has). `hauch plugins wit FOLDER` writes the newest ones.

- **Every call meets a fresh instance.** Nothing stays in memory from one call to the next: keep what must last in
  `storage`.
- **Limits:** 2 s a call, then it is ended; its memory as the manifest says, for all its memories together; at most
  16 MiB handed to Hauch at once. A plugin may not wait (no sleep, no blocking read): that ends the call too. A
  plugin that fails is skipped and its error goes to Hauch's log.
- **Its page:** a plugin never draws itself. `show` describes a page of blocks — card, row, list, text, note,
  picture, button, switch, field, choice — and Hauch draws them in its own look on the page "Plugins" (at most 1000
  blocks, 8 deep, texts up to 10 000 bytes, 16 PNG or JPEG pictures up to 2048 pixels a side). A click comes
  back to `handle` with every field's value; it returns the page after.
- **Logging:** `log` lines show in Hauch's log with the plugin's name (at most 100 a call).
- No network and no files: a component's standard library may import WASI, and Hauch links it with nothing granted —
  its clocks and random numbers work, everything else is empty.

## Build, try, release

```sh
scripts/release.sh 0.1.0          # dist/plugin.wasm and dist/plugin.json
hauch plugins install ./dist      # try it in Hauch from the folder
hauch plugins filter "Na, hallo Welt!"
```

A tag publishes a release with both files (`.github/workflows/release.yml`):

```sh
git tag v0.1.0 && git push --tags
```

Then anyone installs it with `owner/repo` on Hauch's page "Plugins" or `hauch plugins install owner/repo`; Hauch
looks for a newer release once a day.

## A plugin for Glut

`glut/` holds the same parts for [Glut](https://glut-ai.com), the agent harness: `plugin.base.json`, `rust/` and
`wit/` (`glut.wit` and the shared base; `glut plugin wit glut/wit` writes the newest). Its example offers the model
one tool, `days`, which counts the days between two dates, and asks for nothing but the right `tool`. A bigger one
that runs commands and reads files: [glut-test-summary](https://github.com/axiomata-labs/glut-test-summary).

- **Manifest:** `app` is `glut`, `interface` `0.1.0`, `provides` `tools` and `call-tool`.
- **Rights:** `tool` — offer tools to the model (at most 16, a description of at most 500 characters, their
  arguments as a JSON Schema); `files` — read the session's folders through Glut's guard and read rules, never
  write; `command` — run a command through Glut's gate and in its sandbox, asked like the model's own and with a time
  limit of at most 600 s; `storage` as above. Without a right, its calls return an error.
- **The model's call** reaches `call-tool(name, arguments)` with the arguments as a JSON object; what it returns is
  shown to the model as data, never as the user's words. Calling a plugin's tool is asked in no mode — a plugin
  without rights changes nothing —, but every command it runs is judged one by one, on a card that names it.
- **Limits:** a fresh instance per call within its memory; the time Glut spends on its commands and the owner's
  answers does not count against it, up to 64 calls into Glut and 15 minutes a tool call.
- **Its page** is drawn in Glut's Plugins tab (⌃X P) from the same blocks.

```sh
scripts/release.sh 0.1.0          # dist/ from glut/ once the top holds no plugin (or: scripts/release.sh 0.1.0 glut)
glut plugin add ./dist             # try it in Glut from the folder
glut plugin add owner/repo         # from a release
```

Licensed under either of [Apache License, Version 2.0](LICENSE-APACHE) or [MIT license](LICENSE-MIT) at your option.
