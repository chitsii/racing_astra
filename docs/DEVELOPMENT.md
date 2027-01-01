# ASTRA / AIRBORNE をビルドする

開発環境では Rust 1.100.0 を使いました。OS ごとに次のツールが必要です。

- **Windows 10 / 11 x64** では Rust の MSVC ツールチェーンと、Visual Studio Build Tools の「C++ によるデスクトップ開発」（Windows SDK を含む）を使用します。
- **macOS 12 以降** では Rust と Xcode Command Line Tools を使用します。ゲームの起動には Metal と BC7 圧縮テクスチャに対応した GPU が必要です。

素材は `assets`、描画用の WGSL コードは `shaders` にあります。初回のビルドでは Cargo が依存パッケージを取得するため、インターネット接続が必要です。Windows 版では mach-dxcompiler-rs が固定バージョンの DirectX Shader Compiler を取得し、静的にリンクします。

## 起動

プロジェクト直下で実行します。

~~~text
cargo run --locked --release -- --window
~~~

Windows では描画方式を自動選択します。起動引数に `--vulkan` または `--dx12` を加えると片方に固定できます。Mac では Metal を使用します（`--metal` は省略可）。

Windows 版のセーブ先は従来どおり `%LOCALAPPDATA%\AstraGT\Airborne`、Mac 版は `~/Library/Application Support/AstraGT/Airborne` です。古い版へ戻す前にフォルダーをコピーしておくと、新しい形式のリプレイと設定を保護できます。

## 動作確認

~~~text
cargo test --locked --release
python tools/check_play.py
python tools/check_lines.py
~~~

Python 3.11 以上で実行できます。2 本のスクリプトは CPU 戦、1 対 1、チャレンジ、タイムアタック、ブレイクラインでの走法を比較します。どちらも描画と外部通信は行いません。

### 2 人対戦

外部の探索・中継サービスを含めて接続を試す場合は、次のコマンドを実行します。

~~~text
cargo build --locked --release
cargo test --locked --release link::tests -- --ignored --nocapture --test-threads=1
python tools/pair.py 1 2 auto
~~~

`pair.py` は `target/release/astra.exe`（Mac では `target/release/astra`）を 2 プロセス起動し、別々の保存先と一時的な対戦パスワードを使って勝者やタイム、攻防の結果を照合します。引数は走行速度の倍率、レース数、接続方式（`auto`、`lan`、`relay`）の順です。外部サービスを使わない場合は `python tools/pair.py 1 2 lan` だけを実行します。

末尾に `window` を付けると、非表示のウィンドウを 2 枚開いて描画と音声も実行します。この場合の倍率は 1、レース数は 1〜10 です。`ASTRA_EXE` 環境変数で配布版の実行ファイルを指定できます。ログは `shots` に出力されます。

## Mac 用の ZIP を作る

Mac 上で Python 3.11 以上を使います。Apple Silicon と Intel の両方に対応する場合は、次のコマンドで 2 種類の実行ファイルを作り、1 つのアプリにまとめます。

~~~sh
rustup target add aarch64-apple-darwin x86_64-apple-darwin
python3 tools/package_macos.py --universal --smoke
~~~

`dist/ASTRA-macOS-Universal.zip` にアドホック署名した `ASTRA.app` と `遊び方.txt` が入ります。手元の Mac の CPU だけを対象にする場合は `--universal` を省略できます。素材、シェーダー、ライセンスはアプリ内の `Contents/Resources` に収めます。署名後はこのフォルダーを変更しないでください。

`--smoke` は ZIP を一時ディレクトリに展開し、`codesign` で全アーキテクチャの署名を検査します。そのあと実機の CPU でゲームを起動し、一時的な保存先を使って Metal でのメニュー表示と走行を確認します。ログと画像は `target/mac-package` に残ります。

## Windows 用の ZIP を作る

Python 3.11 以上と pefile を使います。次の例では uv を利用します。

~~~text
uv venv --python 3.11
uv pip install pefile
cargo fetch --locked --target x86_64-pc-windows-msvc
.venv\Scripts\python.exe tools\notices.py
.venv\Scripts\python.exe tools\package.py --smoke
~~~

`dist/ASTRA-Windows-x64.zip` と SHA-256 の照合用ファイルができます。MSVC のランタイムも静的にリンクします。`--smoke` を付けると、ZIP の内容を照合して日本語と空白のあるパスに展開し、異なる作業ディレクトリから起動してメニューと走行を確認します。

両方の描画方式に対応した GPU で、ZIP の中身から同じシーンを描画して比較できます。

~~~text
uv pip install numpy pillow
.venv\Scripts\python.exe tools\check_render.py
~~~

`tools/package.py --edition Test` のように出力先を分けた場合は、`ASTRA_ARCHIVE` 環境変数に `dist/Test/ASTRA-Windows-x64.zip` を指定してください。

## ソースの案内

| 関心のある機能 | 主なファイル |
| --- | --- |
| 空と海、GPU リソース | [gpu.rs](../src/gpu.rs)、[wave.rs](../src/wave.rs)、[shaders](../shaders) |
| コースと背景 | [track.rs](../src/track.rs)、[world](../src/world) |
| 毎秒 120 回の車両計算、ジャンプと回避 | [car/action](../src/car/action) |
| 壁の出現と通過、CPU の判断 | [breakline.rs](../src/race/breakline.rs)、[pursuit.rs](../src/race/pursuit.rs) |
| フレンド対戦の接続、入力履歴、再同期 | [link.rs](../src/link.rs)、[rollback.rs](../src/rollback.rs)、[anchor.rs](../src/rollback/anchor.rs) |
| バトル練習と結果画面からの再挑戦 | [school.rs](../src/game/school.rs)、[retry.rs](../src/game/retry.rs) |

海面や大気の描画コードは、別のプロジェクト（開発名 `racing`）から取り込みました。[元の 23 ファイルの SHA-256](engine-source.sha256) は取り込み時点の記録です。本作のビルドに元のプロジェクトは不要です。

`tools` の素材制作用スクリプトで使うライブラリは [requirements.txt](../tools/requirements.txt) に記載しています。元の録音やスキャンデータなどの制作途中のファイルはリポジトリに含めていません。素材を作り直す場合のみ、対応する元データを `source_art` に用意します。

- UI の日本語を追加したら Noto Sans JP を用意し、`python tools/prepare.py fonts` で文字セットを更新します。
- 車両メッシュを作り直したら `tools` で `npm ci` を実行し、プロジェクト直下で `node tools/lod.mjs` を実行して距離別のインデックスを更新します。

[動作確認の記録](verification.md) ・ [README に戻る](../README.md)
