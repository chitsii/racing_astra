# ASTRA  /  AIRBORNE

本作のコース、車名、架空のブランド、ドライバー、競技はフィクションです。

## エンジンと制作

別のプロジェクト（開発名 `racing`）で作った Rust / wgpu の描画エンジンから、海面の FFT シミュレーション、大気散乱、雲、照明、GPU リソース管理を引き継ぎました。
本作では道路や地形、車両の描画に加え、走行物理、レースのルール、音声、UI、通信対戦を実装しました。
[ライセンスの適用範囲](docs/ASSETS.md)と[本作の MIT ライセンス](LICENSE)を同梱しています。

## 車両

SOLARE Vela GT は [Car Concept](https://github.com/KhronosGroup/glTF-Sample-Assets/tree/main/Models/CarConcept) の車体形状を加工して使用しています。

- Car Concept © 2024, Darmstadt Graphics Group GmbH. Model and textures by Eric Chadwick.
- [Original credits and description](https://github.com/KhronosGroup/glTF-Sample-Assets/blob/main/Models/CarConcept/README.md)
- [Creative Commons Attribution 4.0 International](https://creativecommons.org/licenses/by/4.0/)
- ゲーム向けに寸法、マテリアル、車体の細部、灯火、内装、可動部分、空力パーツを変更しました。元のマーク類を取り除き、独自の塗装とリバリーを追加し、描画距離別のメッシュに変換しました。権利者による本作の承認や後援を示すものではありません。

TATSUMI Roku RS、HALCYON Lynx R、FORGE Kestrel RX、ORBITAL Nova LM、MONARCH Arden V12 は本作用に設計した車両です。

## 背景

地面、岩、樹木などに [Poly Haven](https://polyhaven.com/license) の CC0 素材を使用しています。
[素材別の名称、作者、配布ページ](docs/ENVIRONMENT.md)を同梱しています。

## 書体

- Barlow / Barlow Condensed © 2017 The Barlow Project Authors. [Barlow](assets/barlow-OFL.txt) ・ [Barlow Condensed](assets/barlowcondensed-OFL.txt)
- [Noto Sans JP](https://github.com/google/fonts/tree/main/ofl/notosansjp) の日本語フォントを固定ウェイト化し、ゲーム用の文字に限定して UIJP として収録しています。[SIL Open Font License 1.1](assets/notosansjp-OFL.txt)

## サウンド

全16曲は本作用に Sound で生成したオリジナルのインストゥルメンタルです。

| エリア | BGM |
| --- | --- |
| メニュー | Horizon |
| アズーラ海岸 | Velocity |
| 霧雨峠 | Altitude |
| ルミア港 | Afterglow |
| レッドメサ峡谷 | Redline |
| ノールリス雪原 | Polar Light |
| みらい環状線 | Zero Hour |
| スカイブレイク空中回廊 | Freefall |
| ワイルドファイア荒野 | Black Rock |
| インバージョン重力環 | Eclipse |
| ゼファー浮遊群島 | Silver Wings |
| カルデラ火山帯 | Furnace |
| クエーサー軌道都市 | Quasar |
| カスケード渓谷 | Cascade |
| タイフーン海洋基地 | Typhoon |
| メリディアン天空都市 | Meridian |

エンジン音、風景音、ジャンプの噴射音、踏みつけと迎撃の打撃音などは、Sound で本作用に生成した素材を編集し、ゲーム内のリアルタイム合成と組み合わせています。

## ソフトウェア

Rust、wgpu、winit、iroh、cpal、lewton ほかを使用しています。
[依存パッケージの著作権表示とライセンス本文](docs/THIRD_PARTY.txt)を同梱しています。
Windows 版では DirectX 12 向けに [Mach 版 DirectX Shader Compiler](https://github.com/DouglasDwyer/mach-dxcompiler) を静的リンクしています。[関連する著作権表示とライセンス](docs/DXC-LICENSES.txt)を同梱しています。
Mac 版では Metal、AppKit、Core Audio、Game Controller、Core Haptics を使用しています。
開発用のメッシュ最適化には [meshoptimizer](https://github.com/zeux/meshoptimizer) を使用しました。
