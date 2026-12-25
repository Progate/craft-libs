# BrowserOS のための変更（Progate/craft-libs の browseros-<アプリ>）

storytold/craft-libs の、各アプリ（WordCraft・DeckCraft・GridCraft・PhotoCraft・VectorCraft・CADCraft）が固定しているコミットの上に、
BrowserOS の Rust の target（`wasm32-browseros-linux-musl`）で組むための変更を足したブランチ。アプリごとに
craft-libs のコミットが違うので、ブランチもアプリごとに分ける（`browseros-wordcraft`・`browseros-deckcraft`・
`browseros-gridcraft`・`browseros-photocraft`・`browseros-vectorcraft`・`browseros-cadcraft`）。使う側（Progate/packages の browser-word などの `native/Cargo.toml`）は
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

### build.rs が見る target

build.rs は cfg ではなく `CARGO_CFG_TARGET_ARCH` を文字列で見るので、スクリプトの変換にかからない。同じ考えで、
wasm32 をブラウザーとして扱う判定に `CARGO_CFG_TARGET_OS == "unknown"` を足す。

- `crates/dwg/build.rs`: DWG を読む係（`no_dwg_bridge`）を外すのはブラウザーの wasm だけにする
- `crates/fonts-build/src/embed.rs` の `target_is_wasm()`: 焼き込む書体を減らすのはブラウザーの wasm だけにする

### fontconfig の無い Linux で CJK の書体を探す

UI の書体の足りない字を探す係（`crates/ui-contract/src/fonts/on_demand/files.rs`）は、CJK の書体を Linux では決まったパスの一覧と
`fc-match` で探す。BrowserOS には fontconfig が無く、書体は `/usr/share/fonts/opentype/noto/NotoSansJP-Regular.otf` のように一覧に無い
名前で置かれる。そこで、書体のフォルダーにあるファイルを名前（`NotoSansJP`・`NotoSansCJK`・`SourceHanSans` など、地域ごと）でも候補に足す。地域の書体の最後には Noto Sans Mono CJK を置く（全地域の字を持つので、日本語の部分集合の書体しか無い世界でもハングルや簡体字を描ける）。

## 上流に合わせて上げるとき

アプリの取り込みで craft-libs の rev が変わったら、storytold の その rev を該当するブランチに merge し（rebase しない）、
コンフリクトは上流の側を取ってから `python3 browseros/narrow-wasm-cfg.py` をかけ直して commit する。
