# ASTRA / AIRBORNE

Windows と Mac で遊べる 3D アクションレースです。最大 8 台のひとりプレイと、友人との 1 対 1 対戦に対応しています。

[**Windows 版**](https://github.com/chitsii/racing_astra/releases/latest/download/ASTRA-Windows-x64.zip)　·　[**Mac 版（Apple Silicon・Intel 共通）**](https://github.com/chitsii/racing_astra/releases/latest/download/ASTRA-macOS-Universal.zip)　·　[プレイ動画（40 秒・音声あり）](https://github.com/chitsii/racing_astra/releases/download/v2.1.1/ASTRA-Breakline-720p60.mp4)　·　[遊び方](遊び方.txt)　·　[リリース一覧](https://github.com/chitsii/racing_astra/releases)

<picture>
  <source media="(prefers-reduced-motion: reduce)" srcset="docs/media/airborne.jpg">
  <img src="docs/media/breakline.webp" width="100%" alt="スカイブレイク空中回廊で隣の車と競り合い、オレンジの壁を跳び越えて空中のリングを抜けるプレイ映像">
</picture>

## はじめかた

- **Windows 10 / 11（x64）** では、ZIP を「すべて展開」して `ASTRA` フォルダーの `ASTRA.exe` を開きます。
- **macOS 12 以降** では、ZIP を展開し、`ASTRA.app` を「アプリケーション」に移して開きます。Metal と BC7 圧縮テクスチャに対応した GPU が必要です。Mac 版はアドホック署名済みで、Apple の公証は受けていません。開発元の警告が出た場合は、配布元を確認したうえで [Apple の案内](https://support.apple.com/ja-jp/102445)をご覧ください。

初めて遊ぶときは「バトル練習」で、W で加速、A / D で旋回、Space でジャンプを試せます。[動作確認の記録](docs/verification.md)に各 OS での検証範囲をまとめています。

## ゲームデザイン

速く走ることと相手との駆け引きを、シンプルなコアループにまとめることを目指しました。操作の種類を増やさず、少ないアクションに複数の役割を持たせています。加速と攻防に同じ燃料を使うのも、そのためです。

## 技術と実装

### P2P対戦のセキュリティとプライバシー

フレンド対戦は、信頼できる相手と 2 人で遊ぶことを想定しています。**直接接続では、対戦相手に自分の IP アドレスが分かります。** これを避けたい場合は、2 人とも「中継のみ」を選んでください。

| 接続方式 | 通信経路と IP アドレスの扱い |
| --- | --- |
| 自動 | 直接接続を優先し、難しい場合は中継します。直接接続を試す段階で相手と IP アドレスを交換することがあります。 |
| 中継のみ | [直接通信と LAN 内の探索を無効にし](src/link.rs#L46-L76)、すべての対戦データを中継サーバー経由で送ります。 |
| LAN 限定 | 同じネットワーク内で相手を探して直接接続します。外部の探索・中継サービスは使いません。 |

どの方式でも、[iroh のエンドツーエンド暗号化](https://docs.iroh.computer/concepts/security-privacy)で対戦データを保護します。中継事業者もデータの中身は読めませんが、接続元の IP アドレス、接続時刻、中継したデータ量は把握できます。「自動」と「中継のみ」では、接続先の探索にも外部サービスを使います。

ゲームがやり取りするのは車両やレースの設定、操作入力、同期に必要な状態などです。対戦相手とファイルを共有したり、相手の PC を遠隔操作したりする機能はありません。

ルーム作成時に[14 文字の対戦パスワードをランダムに生成](src/link.rs#L11-L21)します。双方の PC が手元のパスワードから認証用の鍵を作り、[接続相手を確認](src/link.rs#L103-L116)します。ゲームはパスワード自体を送信せず、セーブデータにも保存しません。

**パスワードを知っている第三者が、友人より先に入室することがあります。** ルームごとに自動生成されたパスワードを使い、対戦相手にだけ伝えてください。2 人が接続した後は[追加の接続を拒否](src/link.rs#L211)します。通信の暗号化や認証だけでは、改造したゲームによる不正行為までは防げません。

<details>
<summary>公開版 2.1.1 の制約と依存ライブラリの確認結果（2026 年 12 月 27 日）</summary>

- [iroh 1.7.0](https://github.com/chitsii/racing_astra/blob/v2.1.1/Cargo.lock#L1818-L1819) を使用しています。中継プロトコルは[既定の設定](https://docs.rs/iroh/1.7.0/iroh/endpoint/struct.Builder.html#method.min_relay_protocol_version)でバージョン 1 と 2 も許可しています。これらの旧版では、悪意のある中継サーバーによって通信が途切れるおそれがあります。[iroh 開発元の勧告](https://github.com/n0-computer/iroh/security/advisories/GHSA-6c8f-xpqm-ff3v)では、中継サーバーの更新後にプロトコルのバージョン 3 以上を必須にするよう推奨しています。
- Windows 版の `cargo tree` に含まれる実行・ビルド用の依存パッケージ 361 件を [RustSec](https://rustsec.org/) の公開情報と照合しました。該当したのは [ttf-parser](https://rustsec.org/advisories/RUSTSEC-2026-0192.html) と [chrono](https://rustsec.org/advisories/RUSTSEC-2026-0543.html) の保守終了の通知です。この照合の対象は公開済みの情報に限られます。

</details>

### 入力の同期とロールバック

シミュレーションは毎秒 120 回の固定ステップで進めます。車両の挙動計算から[コース上の判定](src/race/breakline.rs)まで、この 1/120 秒を 1 ティックとして扱います。

1 ティック分の入力は 4 バイトに収め、通常は 4 ティック間隔でまとめて送信します。一部のボタンが押されたときや、操作量がしきい値をまたいだときは送信間隔を短くします。

走行中は自分の入力を即座に反映し、まだ届いていない相手の入力を直前の状態から予測します。各ティックの状態と双方の入力を履歴に残し、実際の入力と予測が食い違った場合は、最初にずれたティックの直前まで[巻き戻して再計算](src/rollback.rs)します。勝敗の判定には双方の入力が揃った時点の状態を使います。

この入力履歴と再計算の仕組みは、[対戦後のリプレイや練習](src/game/retry.rs)にも使っています。試合結果を変えないまま同じ場面へ戻り、自分の操作だけを変えてその先を再計算できます。

### 描画

ゲーム本体は Rust で実装し、[描画](src/gpu.rs)には wgpu を使っています。Windows では Vulkan または DirectX 12、Mac では Metal で描画します。

日中の[空の色](shaders/sky.wgsl)は、大気中で太陽光がどのように散乱するかを計算して求めます。海のあるコースでは、波長の異なる波を GPU 上で合成し、波の傾きに合わせて[空を水面に映します](shaders/sea.wgsl)。

[ビルド](docs/DEVELOPMENT.md)　·　[検証](docs/verification.md)　·　[MIT ライセンス](LICENSE)　·　[素材](docs/ASSETS.md)　·　[クレジット](CREDITS.md)
