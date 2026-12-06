# BrowserOS のための変更（Progate/craft-libs の browseros-<アプリ>）

storytold/craft-libs の、各アプリ（WordCraft・DeckCraft・GridCraft）が固定しているコミットの上に、
BrowserOS の Rust の target（`wasm32-browseros-linux-musl`）で組むための変更を足したブランチ。アプリごとに
craft-libs のコミットが違うので、ブランチもアプリごとに分ける（`browseros-wordcraft`・`browseros-deckcraft`・
`browseros-gridcraft`）。使う側（Progate/packages の browser-word などの `native/Cargo.toml`）は
`[patch."https://github.com/storytold/craft-libs"]` と `[patch.crates-io]`（craft-libs が持つ krilla・hayro などの fork）で
このブランチのコミットを指す。

## 変更

### `cfg(target_arch = "wasm32")` はブラウザーの wasm を指す

上流は wasm32 をすべてブラウザーとして扱い、wasm-bindgen・web-sys・js-sys の経路（ブラウザーの保存先・時計・
ファイルの選択・貼り付け板）を選ぶ。BrowserOS は wasm32 だが、スレッド・ファイル・時計が Linux の syscall で動く
環境なので、Linux と同じネイティブの経路を通す。`.rs` と `Cargo.toml` の `target_arch = "wasm32"` を、
`all(target_arch = "wasm32", target_os = "unknown")` に変える。上流がすでに OS まで見ている
`all(target_arch = "wasm32", target_os = "unknown")` と `all(target_arch = "wasm32", not(target_os = "unknown"))` は
変えない。Progate/wordcraft の fork が `crates/`・`apps/` にかけている変換と同じ。

変換は手で直さず `browseros/narrow-wasm-cfg.py` でかける。上流を取り込むたびにかけ直すため。

## 上流に合わせて上げるとき

アプリの取り込みで craft-libs の rev が変わったら、storytold の その rev を該当するブランチに merge し（rebase しない）、
コンフリクトは上流の側を取ってから `python3 browseros/narrow-wasm-cfg.py` をかけ直して commit する。
