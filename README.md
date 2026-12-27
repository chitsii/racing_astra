# ASTRA / AIRBORNE

Windows 10 / 11（x64）向けの 3D アクションレースで、最大 8 台のひとりプレイと、友人との 1 対 1 対戦に対応しています。

[**Windows 版をダウンロード**](https://github.com/chitsii/racing_astra/releases/latest/download/ASTRA-Windows-x64.zip)　·　[プレイ動画をダウンロード（40 秒・音声あり）](https://github.com/chitsii/racing_astra/releases/download/v2.1.1/ASTRA-Breakline-720p60.mp4)　·　[遊び方](遊び方.txt)　·　[リリース一覧](https://github.com/chitsii/racing_astra/releases)

<picture>
  <source media="(prefers-reduced-motion: reduce)" srcset="docs/media/airborne.jpg">
  <img src="docs/media/breakline.webp" width="100%" alt="スカイブレイク空中回廊で隣の車と競り合い、オレンジの壁を跳び越えて空中のリングを抜けるプレイ映像">
</picture>

## ゲームデザイン

速く走ることと相手との駆け引きを、シンプルなコアループにまとめることを目指しました。操作の種類を増やさず、少ないアクションに複数の役割を持たせています。加速と攻防に同じ燃料を使うのも、そのためです。

## 技術と実装

ゲーム本体は Rust で実装し、[描画](src/gpu.rs)には wgpu（Vulkan、DirectX 12）を使っています。

日中の[空の色](shaders/sky.wgsl)は、大気中で太陽光がどのように散乱するかを計算して求めます。海のあるコースでは、波長の異なる波を GPU 上で合成し、波の傾きに合わせて[空を水面に映します](shaders/sea.wgsl)。

シミュレーションは毎秒 120 回の固定ステップで進めます。車両の挙動計算から[コース上の判定](src/race/breakline.rs)まで、この 1/120 秒を 1 ティックとして扱います。

[フレンド対戦の通信](src/link.rs)には iroh を使っています。自動接続では P2P を優先し、直接接続が難しい場合は暗号化したデータを中継します。1 ティック分の入力は 4 バイトに収め、通常は 4 ティック間隔でまとめて送信します。一部のボタンが押されたときや、操作量がしきい値をまたいだときは送信間隔を短くします。

走行中は自分の入力を即座に反映し、まだ届いていない相手の入力を直前の状態から予測します。各ティックの状態と双方の入力を履歴に残し、実際の入力と予測が食い違った場合は、最初にずれたティックの直前まで[巻き戻して再計算](src/rollback.rs)します。勝敗の判定には双方の入力が揃った時点の状態を使います。

この入力履歴と再計算の仕組みは、[対戦後のリプレイや練習](src/game/retry.rs)にも使っています。試合結果を変えないまま同じ場面へ戻り、自分の操作だけを変えてその先を再計算できます。

[ビルド](docs/DEVELOPMENT.md)　·　[検証](docs/verification.md)　·　[MIT ライセンス](LICENSE)　·　[素材](docs/ASSETS.md)　·　[クレジット](CREDITS.md)
