# ライセンスの適用範囲

ASTRA / AIRBORNE のソースコード、シェーダー、開発ツール、説明書と、本作用のオリジナル素材には、作者が許諾できる範囲で [MIT License](../LICENSE) を適用します。改変、再配布、商用利用が可能です。コピーやソフトウェアの重要な部分を配布するときは著作権表示と許諾文を残してください。

本作用のオリジナル素材には独自設計の車体、コース用の造形、UI、Sound で生成した楽曲と効果音が含まれます。[制作クレジット](../CREDITS.md) に曲名と素材の出典を記載しています。

## 外部の素材

次の素材にはそれぞれの配布元の条件が適用されます。ゲーム内で加工したもの、他のデータと一緒に格納したもの、映像に写るものも含みます。

| 対象 | 出典と条件 |
| --- | --- |
| SOLARE Vela GT のもとになった車体形状（`assets/vela.car` と `assets/vela.lod`） | [Car Concept](https://github.com/KhronosGroup/glTF-Sample-Assets/blob/main/Models/CarConcept/README.md) © 2024 Darmstadt Graphics Group GmbH, model and textures by Eric Chadwick. [CC BY 4.0](https://creativecommons.org/licenses/by/4.0/)。出典、ライセンス、変更点を [CREDITS.md](../CREDITS.md) に記載しています。再利用時にも表示を引き継ぎ、ご自身の変更点を明記してください。 |
| 路面、地形、岩、樹木などに使用したスキャンデータ | [Poly Haven](https://polyhaven.com/license) の [CC0 1.0](https://creativecommons.org/publicdomain/zero/1.0/)。[素材と作者の一覧](ENVIRONMENT.md) |
| Barlow、Barlow Condensed、UIJP（Noto Sans JP を加工） | SIL Open Font License 1.1。各書体の著作権表示とライセンスは [Barlow](../assets/barlow-OFL.txt)、[Barlow Condensed](../assets/barlowcondensed-OFL.txt)、[Noto Sans JP](../assets/notosansjp-OFL.txt) を参照してください。 |

## ライブラリとコンパイラ

依存ソフトウェアは各権利者のライセンスに従います。Windows 版には [Rust パッケージの著作権表示とライセンス](THIRD_PARTY.txt) と [DirectX Shader Compiler 関連のライセンス](DXC-LICENSES.txt) を含めています。Mac 版には対象 CPU ごとの依存パッケージをまとめた一覧を `ASTRA.app/Contents/Resources/docs/THIRD_PARTY.txt` に収録しています。

ゲーム一式を再配布する場合は `LICENSE`、`CREDITS.md`、`docs` 内の表示、`assets` 内の書体ライセンスを一緒に渡すと、これらの出典と表示を引き継げます。
