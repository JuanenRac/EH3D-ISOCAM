<p align="center">
  <img src="images/EH3D_BANNER.svg" alt="EH3D-ISOCAM banner" width="100%">
</p>

# <img src="images/brand/icon-64.png" alt="" width="40" height="40" align="absmiddle"> EH3D-ISOCAM
<p align="center"><a href="README.md">🇺🇸 English</a> | <a href="README_spa.md">🇪🇸 Español</a> | <a href="README_fra.md">🇫🇷 Français</a> | <a href="README_ita.md">🇮🇹 Italiano</a> | <a href="README_deu.md">🇩🇪 Deutsch</a> | <a href="README_zho.md">🇨🇳 中文</a> | 🇯🇵 <b>日本語</b> | <a href="README_por.md">🇵🇹 Português</a></p>

### Gerber レイヤーからの銅箔の絶縁ミリング：正確なオフセット、複数パス、隙間の確認

<p align="center">
  <img src="https://img.shields.io/badge/License-GPL%203.0--or--later-blue.svg" alt="GPL 3.0 or later">
  <img src="https://img.shields.io/badge/Stack-Rust-DEA601.svg" alt="Rust">
  <img src="https://img.shields.io/badge/Languages-8-00E5FF.svg" alt="Languages">
  <img src="https://img.shields.io/badge/Version-0.2.4-0f6cbd.svg" alt="Version">
  <img src="https://img.shields.io/badge/Maturity-scaffolding-FFB020.svg" alt="Maturity">
</p>

---

**正直さの確認 - 現在実際に動くもの：** Rustライブラリとコマンドラインプログラム（`eh3d-isocam`）で、コンピュータ上で動くテストが672件あります。Gerberレイヤーの銅の周囲に1本または複数のミリング工具の経路を描き、残りの銅を除去し、切削の向き・開始点・順序を選び、ドリルファイルと基板外形を読み書きし、基板を両面およびパネル用に配置し、設計ルールを確認し、GコードまたはHP-GLを書き出します。ウィンドウ（`--features gui` でビルド）ではレイヤー、ドリルファイル、基板外形、マスクレイヤー、基準点の表を開き、基板を裏返してパネルに並べ、銅・穴・外形・経路を描画し、コマンドラインと同じファイルを書き出せますが、画面ではまだ確認しておらず、実機では試しておらず、実際のファイル群での確認もしていません。

---

> **安全とセキュリティの状況：** このプログラムは機械を制御せず、安全システムでもありません。出力は、機械で何かを実行する前に人が確認する必要があります。ここにあるものは実機で動かしたことがありません。


## 📋 ひと目で

| | |
|---|---|
| バージョン | `0.2.4` |
| 成熟度 | 足場 |
| テスト | 672 |
| 技術スタック | Rust |
| 実機での動作 | 未試験：ここにあるものは機械で動かしたことがありません |

**移動先：** [概要](#-概要) · [アーキテクチャ](#-アーキテクチャ) · [クイックスタート](#-クイックスタート) · [テスト](#-テスト) · [構成](#-リポジトリの構成) · [関連](#-関連プロジェクト)

## 🚦 プロジェクトの状況

各行はこのリポジトリの一部分で、信号は今日どこまで進んでいるかを示します。計画ではなく、リポジトリが示せるもの（テスト、ビルド、実行）に基づいて書かれています。

🟢 完了・検証済み · 🟡 動作する（既知の制限あり） · 🟠 一部のみ、または未検証 · 🔴 未実装または動作しない

| 領域 | 状態 | ここでの意味 |
|---|---|---|
| コア | 🟡 | Gerberレイヤーの銅の周囲に1本または複数のミリング工具の経路を描き、残りの銅を除去し、切削の向き・開始点・順序を選び、工具が入らない狭い隙間を報告し、GコードまたはHP-GLを書き出します。通常の入力と壊れた入力でコンピュータ上でテスト済みで、実際のファイル群ではテストしていません。 |
| ファイルと配置 | 🟡 | ドリルファイルと基板外形を読み書きし、基板を両面およびパネル用に配置し、位置合わせ穴を追加し、設計ルールを検出位置つきで確認します。コンピュータ上でテスト済みで、他のプログラムが書いたファイルや実機では試していません。 |
| 強制アイソレーション・補正・マスク | 🟡 | 工具が入らない隙間に沿う強制経路、軽い経路、基準点によるスケールと補正、ソルダーマスクの開口部、単位とパスのプレビュー。生成したレイヤーと破損入力でコンピュータ上でテストしましたが、実際の基板や機械では試しておらず、補正はカメラの実測値と比較していません。 |
| コマンドライン | 🟡 | `eh3d-isocam` はライブラリと同じ関数を実行して結果を表示します。エラーはメッセージと 0 以外の終了コードで返ります。 |
| テスト | 🟡 | 672 件のテストが通ります（`cargo test`）。通常ケース、境界ケース、破損入力を含みます。固定シードによるテーブルの移動範囲を持つ Bungard 機のシミュレーション（障害の注入と復旧を含む）も含まれます。 |
| セキュリティ | 🟡 | 安全な Rust のみ（`forbid(unsafe_code)`）。受け取ったファイルでパニックせず、不正な値は理由付きのエラーになります。独立したレビューはありません。 |
| ウィンドウ | 🟠 | 作成済み（egui、`--features gui`）：レイヤーを開くかドロップ、拡大縮小と移動、主なパラメーターの編集、書き出し。ロジックはテスト済みで、リリース版のプログラムが画像に描き出します（`--shot`）が、画面で実際に使った人はまだいません。 |
| 実機 | 🔴 | 未試験：ここにあるものは機械で実行したことがありません。 |
| ドキュメント | 🟡 | 8 言語の README、変更履歴、`docs/` から描いた 2 枚の図。 |

## 🎯 概要

* **格子上の銅箔**（`bitmap`）：パッド（円、長方形、長円）、配線、領域を、選んだ大きさのセルに描きます。格子には重なりがないため、重なった配線とパッドは 1 つの塊になり、特別な場合分けは不要です。メモリに収まらない格子は拒否されます。
* **正確な距離**（`eh3d-raster`）：各セルから最も近い銅箔までの距離を正確に計算し（総当たりと照合してテスト）、1 パスの経路は距離が工具半径に等しい線として閉じたポリラインで追跡し、半セルの許容差で間引きます。以降のパスはそれぞれ 1 ステップオーバーずつ外側です。
* **工具にできないこと**（`isolate`）：離れた 2 つの銅箔が工具幅より近いと、その間を通る経路はありません。`check` がその場所を一覧し、確認するまで（または `--force`）`isolate` は G コードを書きません。G コード（`src/gcode.rs`）は経路間で工具を持ち上げ、選んだ深さまで下げ、次に最も近い経路を切ります。
* **完全に読み込めなかったレイヤーは絶縁されません** (`isolate`): レイヤーのリーダーがエラーや疑わしい点（ファイルが途中で切れている、または別の単位の可能性）を見つけた場合、またはドリルファイルが穴やスロットを除外している場合、`isolate` は書き出しを拒否して理由を示します。描画されない銅の場合と同じく、`--force` でそれでも書き出せます。ウィンドウも同様に拒否し、「それでも書き出す」のチェックを入れた場合にのみ書き出します。
* **Bungard 機械向けの HP-GL**（`src/hpgl.rs`）：出力ファイルの拡張子が `.plt` のとき、各パスを 1 mm あたり 40 単位の HP-GL プロット ファイルとして書き出し、パスごとに 1 本のペンを使います。Bungard 機械のルーティング プログラムが読む形式です。
* **複数の工具と残り銅**（`isolate`）：プランには最大4本の工具があり、最も太いものが先に切削します。太い工具が細い工具の経路に沿ってすでに切削した箇所は省かれ（残りは開いた区間になります）、太い工具の輪（それぞれ前の輪と重なる）でパスの外側に残った銅を取り除けます。工具の幅が変わるとGコードは工具交換のために停止します。 `around_pads_min_mm` を 0 より大きくすると、幅の広い工具はその幅以上のパッドの周りのリングだけを切削し、最も細い工具が残り(配線と小さなパッド)を担当します。
* **向き・開始点・順序**（`order`）：経路は銅が工具の右側になるように描かれます（時計回りの主軸でのダウンカット）。設定で、これを逆にする（アップカット）、時計回りまたは反時計回りに固定する、閉じた経路を最も近い点・最も低い点・描かれた位置から始める、工具の出発点を決める、経路を描いた順・近い順・順序の一部を反転してさらに短くした順に並べる、ことができます。`info`は各向きの経路数と空中での移動距離を表示します。
* **穴と基板外形**（`src/drill.rs`）：ドリルファイルを読み（Bungardのミル単位のファイルはBungard形式の読み取り器で、メートル法のファイルはスイートの読み取り器で）、整数ミルで書き出します。外形はGerber外形レイヤー、DXF図面、HP-GLプロットファイルから読み、1本ずつ描かれた線は結合され、基板の周囲と切り抜き内側の工具経路はHP-GLまたはルーティング用Excellonファイルとして書き出されます。255 を超える番号の工具を持つドリルファイルでは、通知とともに空き番号へ振り直されるため、2 つの工具が 1 つになることはありません。 `--excellon-format 2.4`（または `excellon_format = 2.4`）を指定すると、ドリルファイルの座標は小数点の前2桁・後4桁（`X012340` は 1.2340 in）で読み書きされ、ゼロの扱いはヘッダーに従います。自身の形式を宣言しているファイルはその形式のままです。 `route` の外形切削用 Excellon ファイルも同じ形式で書き出されます。
* **両面・パネル・位置合わせ穴**（`transform`）：レイヤー・穴・外形をまとめて裏返し、90度単位で回転し、パネル上に繰り返します。位置合わせ穴は、裏返した基板が同じ位置に見つけられるよう基板の外側に置かれます（軸上の3つ目の穴で、半回転した同じ基板と区別できます）。
* **設計ルール**（`drc`）：ルールより細い銅、ルールまたは工具の幅より近い銅片、ルールより銅の少ない穴の周囲を、ミリメートルの位置つきで報告します。
* **1つの設定ファイル**（`src/config.rs`）：調整できる値はすべて既定値のある設定で、`キー = 値`形式のファイル（`examples/isocam.cfg`）または同名のコマンドラインオプションから読み込まれます。
* **強制アイソレーション**（`forced`）：`forced_isolation = yes` にすると、最も細い工具が入らない隙間の中央にも、その隙間が `forced_min_gap_mm` より狭くない限り経路を引きます。各箇所は座標と隙間の幅つきで報告され、それより狭い隙間は一覧に出して手を付けません。初期値はオフで、その場合これらの箇所は報告されるだけです。
* **問題箇所・許容差・位置合わせ穴の距離**（`problems`、`src/config.rs`）：`check` は、何も止めない警告として、`problem_corner_angle_deg` より鋭い内角（丸い工具は切り欠きの先端に銅を残します。既定は 60 度、0 で無効）と、`problem_track_gap_factor` 掛ける工具径より近くに 2 つのパッドがあるトラック（既定は 1.5、0 で無効）も一覧にします。どちらの基準も設定であり、コードに固定されていません。`conflict_tolerance_mm`（既定は 0：どの隙間も受け入れません）は、工具より最大でその分だけ狭い隙間を `check` と `isolate` で受け入れます。位置合わせ穴と基板の距離は `alignment_margin_mm`（既定は 5 mm。この種の他のプログラムは 10 mm に置きます。それは `alignment_margin_mm = 10` です）。
* **ブリッジ、ネット、穴パターン、領域の除去** （`src/drill.rs`、`isolate`、`transform`、`problems`、`legacy`）：`route` は基板をシートに保持するブリッジを残せます（閉じた経路ごとに `tab_count`、初期値は0。残す材料の幅は `tab_width_mm`、ブリッジの間隔は `tab_min_length_mm`）。切削は各ブリッジの中心の手前、ブリッジ幅の半分と工具径の半分の位置で止まります。`isolate --net X,Y` は、点を含むネットだけを工具 `net_tool_mm` で絶縁します。`rubout-area OUT --area X0,Y0,X1,Y1` は、工具 `rubout_lines_tool_mm` の平行線（向きは `rubout_lines_direction`）を書き出して領域を除去します。位置合わせ穴は2、3、6個で、基板の外側、または `alignment_pattern = special` で中心まわりのパターン（ペアの間隔は `alignment_special_a_mm`、追加の4個は `alignment_special_b_mm`）に置けます。競合許容差を設定すると、`check` と `isolate` は、許容差の2倍に `tolerance_warning_margin_mm` を足した値より細い配線と長方形パッドを警告します。旧形式のGerberレイヤーの形式推定は、ファイルが示す単位と基板の大きさを使うようになり、アパーチャ一覧は1つのセルに両辺を書けます（`60x40`）。
* **パッド専用の許容差、輪郭による塗りつぶし、ファイル種別、DXF とプロッタのペン** （`tolerance`、`fill`、`src/filetype.rs`、`src/dxf.rs`、`src/hpgl.rs`）：`conflict_tolerance_scope = pads`（既定は従来どおり `all`）にすると、競合許容差は隣にパッドがある隙間だけに適用され、細い銅の警告もパッドだけを見ます。`rubout-area OUT [LAYER.gtl] --contour FILE`（または `--area`）は、ファイルの閉じたパスを偶奇規則で塗りつぶし（内側のパスは穴）、`rubout_lines_tool_mm` の往復線を引きます。レイヤを渡すと線は銅に合わせて切り取られ、工具全体が銅の上にあり、さらに `rubout_fill_margin_mm` だけ内側になります。実は Excellon・HP-GL・DXF のファイルであるレイヤ（または Gerber レイヤであるドリルファイル）は名前を挙げて拒否され、`kind FILE...` は各ファイルの種類を答えます。`isolate` と `rubout-area` は `.dxf` なら DXF 図面を書きます。`drills IN OUT.plt` はドリルごとに 1 本のペンで穴をプロットし（`hpgl_pen_map = 1:2, 3:1`。指定のないドリルは空いている最小のペンを使います）、`hpgl_pen_speed_cm_s`（0 = 機械側の速度、既定）はあらゆるプロットにペン速度を書き込みます。 `hpgl_isocam_style`(オン)は、元のプログラムと同じ形式でプロットを書き出します。点ごとに `PA` を使い、約75桁ごとに CR LF で行を区切ります。オフにするとコンパクトな形式で書き出します。
* **両面基板とシンプルなドリルファイル** (`src/hpgl.rs`, `src/drill.rs`, `src/filetype.rs`): `hpgl_shift_negative = no` はプロットに基板の座標（負の値を含む）をそのまま残し、プロットとドリルファイルが同じ原点を共有します。`isolate` に `plot_outline = yes` と `--outline ファイル` を与えると、外形のまわりのカット（`route_tool_mm` の工具）がプロットの先頭に `hpgl_outline_pen` のペンで入り、アイソレーションは `hpgl_isolation_pen` のペンになります。`--mirror vertical` は外形の中央を軸に穴を反転します。`ncd_isocam_style = yes` は Bungard のプログラムと同じ形でドリルファイルを書き（`M48` と `%`、工具は番号のみ、繰り返しの座標は省略、CR LF、`M00`）、`ncd_digits` は座標の前をゼロで埋めます。`M48` 行のないドリルファイルも Excellon として認識されます。 プロットを移動する場合、`hpgl_margin_mm` が1枚の基板の絶縁プロットと穴プロットに共通の移動量を決め、位置がずれないようにします。`spindle_wait_s` は G コードでスピンドル始動のたびに待機（`G4`）を書き込みます。
* **軽い経路、スケールと補正**（`optimize`、`fiducial`）：スパイクを取り除き、直線上の点（`optimize_tolerance_mm` 以内）を1つの動きにまとめます（どちらも既定で有効：0.01 mm と 0.02 mm、0 で無効）。作業全体を基板の中心を基準にスケール変更でき、基準点のペア（基板の中心からの相対座標で、マークがあるべき位置と実測位置）から相似変換（2組）またはアフィン近似（3組以上、最小二乗）を求めて、すべての経路と穴に適用します。スケールが1から大きく外れる場合やマークが合わない場合は拒否されます。
* **ソルダーマスク**（`mask`）：開口部を Gerber レイヤーとして書き出します。設計のマスクレイヤーまたは銅のパッドから作り、それぞれ `mask_margin_mm` だけ広げます。配線は覆われたままです。マスクレイヤーがない場合は、すべてのフラッシュのすべての図形（マクロ、ブロックアパーチャ、ステップアンドリピートのコピー）を開口します。描画できないものがあるレイヤーは、`--force` がなければ `mask` が拒否します。
* **単位とプレビュー**（`eh3d-raster`、`src/preview.rs`）：長さには `mm`、`mil`、`in` を付けられ、G-code はインチでも書き出せます。`preview` は銅の上にパスを SVG 図またはテキストで描きます。
* **旧形式のガーバーレイヤー**（`legacy`）：書式指定のないレイヤー（古いプログラムの多くが書く RS-274D）は、アパーチャ一覧（`--apertures`、1行に D コードとそのサイズ）と書式（`--gerber-format 2.3`、`--gerber-zeros`、`--gerber-units`）を与えると読み込めます。拡張ガーバーに書き直されて通常の読み取り器に渡されます。手書きのレイヤーでテストしており、他のプログラムのファイルでは試していません。
* **読み込みとコード別の通知（コマンドライン）：** ファイルはサイズ上限（`--max-bytes N` または `max_input_mb`、既定 64 MiB）付きで読み込まれ、UTF-8 でないテキストは警告（`input-not-utf8`）付きで Latin-1 として読みます。Gerber リーダーの通知は安定したコード付きで表示され、`--hide CODE[,CODE]` でそのコードを省けます。軽量化したパスの注記と切断のブリッジの注記は、何かが変わったときだけ表示されます。 `arc_tolerance_mm` はレイヤーの円弧をどれだけ忠実にたどるかを決めます。 `min_tool_mm`（既定 0.02）は工具の設定が取れる最も細い工具を定め、それより細い工具は設定名付きで拒否されます。`rapid_mm_min`（既定 0、見積りなし）は早送りの速度で、これを使って `info` が作業時間の見積り（切削、下降、移動。スピンドルの待ち時間と手作業の工具交換は含みません）を追加します。 `hpgl_units_per_mm`（既定 40、10～1000）はプロットファイルの 1 mm あたりの単位数を設定し、32767 単位の範囲チェックもこれに従います（100 なら 327 mm）。
* **銅は合成されたとおりのレイヤーです：** ステップアンドリピートのすべてのコピーが描かれ、クリア極性は銅を取り除き、ブロックアパーチャはフラッシュごとに配置され、アパーチャは穴と角を保ちます（合成は EH3D-GERBERVIEWER のものです）。`compose_layers`（yes）、`step_repeat_max_commands`（1000000）、`compose_max_items`（1000000）、`compose_max_cuts`（100000）は設定です。合成できないもの（上限の超過、切り抜きが必要な 20000 を超える頂点の輪郭、`compose_layers = no`）は未描画として表示され、その場合 `isolate` とレイヤー指定の `rubout-area` は `--force` なしでは何も書き出しません。`silk` は領域の穴の周りを彫り、穴と外形をつなぐ切れ目は彫りません。銅から作る `mask` は、合成せずにフラッシュされたままのパッドを使います。穴や角が残るパッドは領域として扱われるため、`around_pads_min_mm` はパッドと見なしません。抜きが多い大きなベタ銅はグリッドの描画が遅くなります。
* **面付けの一部が黙って失われることはありません：** ステップアンドリピート、ブロックアパーチャ、イメージ変換、旧式の座標を含む外形は、切断を計算する前に配置します。クリア極性で描かれた外形や配置できない部分がある外形は拒否します。外形のフラッシュ図形は数を知らせ、ファイルどおりに描けないレイヤーは `--force` がなければ `silk` が拒否します。エラーがある、途中で切れている可能性がある、または単位が異なる可能性がある Gerber 外形は、`--force` がない限り `route` などそれを使う出力を止めます。
* **工具庫の工具**（`src/crib.rs`）：`--crib ファイル`（または `crib_file`）は `eh3d-tools` が書き出す CSV 表を読み、`--crib-fine N`、`--crib-coarse N`、`--crib-route N` がその番号の工具を取り出します。エンドミル、V ビット、彫刻刃が `depth_mm` の深さで切る幅が `fine_tool_mm` または `coarse_tool_mm` になり（V ビットの幅は `2 * 深さ * tan(角度 / 2) + crib_vbit_flat_mm`、最大でも直径まで、1万分の1ミリ未満は切り捨て）、エンドミルの直径は `route_tool_mm` になります。置き換えのたびに標準エラー出力へ知らせ、ドリル、レーザー、ノズルは拒否され、`min_tool_mm` より細い工具は設定名つきで拒否されます。表は工具を選んだときだけ読みます。
* **機械の限界**（`src/machine.rs`）：`machine_profile`（`ccd-mtc`：495 x 325 mm、`ccd2-mtc`：325 x 270 mm）または `machine_x_mm` と `machine_y_mm` がテーブルを、`machine_margin_mm` が縁から保つ距離を、`machine_max_depth_mm` と `machine_max_rpm` が最も深い切削と最も速いスピンドルを決めます。G-code は保存の前に動きを一つずつたどり、動きがテーブルから出る、深すぎる、スピンドルが速すぎるときは行番号つきで拒否されます（`--force` なら理由を示して書き出します）。作業の深さや回転数が限界を超える設定は、設定の読み込み時に拒否されます。すべて初期状態では無効です。`isolate` と `silk` の DXF 図面もテーブルに対して確認されます。
* **判断できないものは止めます：** 読み取れない部分、`$` コマンド、原点を動かすコード（`G92`、`G28`、`G53`、`G10`）、終了後のブロックがあるプログラムは限界の確認を通りません。その回転数で移動がなくても速すぎる主軸の起動を検出し、空運転は主軸が回ったまま停止（`M0`、`M1`）する箇所を知らせます。
* **プログラムの空運転**（`src/simulate.rs`）：`eh3d-isocam simulate プログラム.nc` は任意の G-code プログラムを動作ごとにたどり、長さ、動く範囲、最も深い切削、時間（送りでの切削、切り込み送りでの下降、`rapid_mm_min` での早送り、`G4` の待ち）を表示し、材料へ入る早送り、スピンドルが止まった切削や送りのない切削、終わらないプログラム、破った機械の限界を行番号つきで挙げます。指摘があれば終了コードは 2 です。報告は 8 言語で出ます。
* **深さの段階と高さマップ**（`src/heightmap.rs`）：`depth_step_mm` は各経路を深さごとに切り直し（閉じた経路はもう一周、開いた経路は戻りながら、工具を持ち上げずに）、`--height-map ファイル`（`heightmap_file`）は EH3D-AUTOLEVEL のマップを読み、各切削の Z をその点でのテーブルの下の深さにし、動きは `heightmap_max_segment_mm` 以下の断片に分けます。測定されていない点があるマップや、平らから離れすぎたテーブル（`heightmap_max_range_mm`）は拒否されます。どちらも初期状態では無効です。マップの測定範囲外に出る経路や Z ゼロの位置は拒否されます。`heightmap_extrapolate_edge = yes` ではそこで最も近い端の高さを使い、その旨を知らせます。
* **トラック幅から決める深さ**（`src/crib.rs`）：`--crib-fine-width-mm W` は、工具庫の V ビットや彫刻刃が幅 `W` のトラックを切る深さを求めて `depth_mm` とします。工具が切れない幅やエンドミルは拒否されます。
* **ドリルの短い経路**（`src/drill.rs`）：`drill_order = nearest|optimized`（`--drill-order`）は、工具の順序を保ったまま、各工具の穴を工具の開始点からの短い経路に並べ、`drills` はファイルの順序より移動がどれだけ短いかを知らせます。`file`（初期値）はファイルの順序を保ちます。
* **作業時間**（`src/simulate.rs`）：`rapid_mm_min` を設定すると、`isolate` は書き出した G-code の推定時間も表示します（`simulate` と同じプログラムの走査で、スピンドルの待ち時間は含みません）。早送り速度がなければ何も追加しません。プロットや DXF 図面には時間がありません。
* **ウィンドウのドリル書式** (`src/window.rs`): ウィンドウでも尋ねます。拒否されたドリルファイルは書式の一覧を示す問いを開き（初期選択はなく、クリックしたものだけが選ばれます）、ドリル欄のリストで変更できます。選択はウィンドウを開いている間だけ保持されます。
* **ウィンドウでの空運転**（`src/window.rs`）：「空運転」ボタンは、パスを書き出す場合の G-code を走査し（何も書き出しません）、その時間、動く範囲、最大切込み深さ、指摘をウィンドウの言語で表示します。「機械」グループには早送り速度と機械の限界（`machine_profile`、テーブル、余白、最大切込み深さ、最高スピンドル回転数）があり、限界を超えると指摘になります。
* **画像での工具経路**（`src/toolpath.rs`）：「工具経路を表示」を選ぶと、パスを書き出す場合の G-code を走査し、パスの帯の代わりに機械の実際の動きを描きます。早送りは灰色、下降は赤、切削区間は青（表面のすぐ下）から琥珀色（最も深い切削）までの色で、円弧は円弧として描かれます。画像のズーム、移動、「全体表示」がそのまま使え、設定 `depth_step_mm` はウィンドウのパラメーターになりました。
* **角を避けたブリッジ**（`src/drill.rs`）：`tab_corner_clearance_mm`（既定は 0 で、従来どおり各パスに沿って等間隔に置きます）を設定すると、切断の角に当たるブリッジを、距離の 4 分の 1 ずつパスに沿って動かし、隙間とその両側の距離の範囲でパスの曲がりが合計 20 度以下になる最も近い場所へ移します。そのような場所がないブリッジは元の位置のままで、数えて知らせます（`route` が警告し、ウィンドウが注記を加えます）。ブリッジの数（`tab_count`）、幅（`tab_width_mm`）、2 つの間の最短区間（`tab_min_length_mm`）はウィンドウのパラメーターです。
* **プログラムが書きかけになることはありません：** 書き出すすべてのファイル（G-code、HP-GL、ドリルファイル、図面。コマンドラインとウィンドウの両方）は、本来のファイルの隣の新しいファイルに書いてから名前を変えて置き換えるため、中断やディスク容量不足が起きても古いファイルはそのまま残ります。読み取り専用のファイルは置き換えません。
* **基板まわりの切断の形** (`src/corners.rs`)：`outline_corner_radius_mm`（既定は0で、描かれたとおり角は尖ったまま）は、工具が回る前に外形の閉じた経路のすべての角をその半径の円弧で丸めます。辺が半径に対して短すぎる角（円弧は各辺の半分までしか使えません）には収まる最大の半径が使われ、数えられて報告されます。`outline_min_cutout_mm`（既定は0）は、外形の切り抜き（基板内部の閉じた経路）のうち、外接する箱のどの辺もこの値より長くないものを除外します。どちらも `route` と `plot_outline` の切断に適用され、ウィンドウのパラメータでもあり、ウィンドウは注記で、半径が小さくなった角の数と除外された切り抜きの数を伝えます。
* **機械のテーブルに対する切断の確認：** 設定がテーブルを記述している場合（`machine_profile`、または `machine_x_mm` と `machine_y_mm`、および `machine_margin_mm`）、`route` とウィンドウはテーブルからはみ出す切断を、経路と行き先の位置とともに拒否します。`--force` を付けるとコマンドラインでは警告付きで書き出します。テーブルが記述されていなければ、これまでどおり何も確認しません。ドリルファイルや穴のプロットの穴と、アイソレーションのプロットも同じテーブルに対して確認し、同じように拒否します。
* **リングでの領域除去**（`src/clearing.rs`）：`rubout_style = rings` にすると、`rubout-area` は矩形（`--area`）やファイルの閉じたパス（`--contour`、偶奇塗りなので別のパスの内側のパスは穴）を、往復する線ではなく縁に沿って内側へ進む閉じたリングで埋めます。最初のリングは縁から工具半径の位置、次からは `tool * (1 - rubout_overlap)` ずつ内側で、帯が残る場合は中央にもう 1 本リングを加えます。`rubout_ring_order`（通常は `outside-in`、または `inside-out`）は `ordering` の設定に関係なく G-code で守られます。何かを書き出す前にパスを機械のテーブルに照らして調べ、はみ出すパスは番号と道筋の番号つきで拒否します（`--force` で書き出せます）。この確認は線にも使われます。
* **経路に当てはめた円弧**（`src/arcs.rs`）：`arc_fit_tolerance_mm`（既定は 0 で、従来どおりすべて直線のまま。0.001〜0.5 mm）は、円の上にある短い移動の連なりを、元の多角形からこの距離以内で、1 つの `G2` または `G3` に置き換えます（円から最も離れた点と最長の区間の矢高の合計がこの範囲に収まります）。`isolate` は節約した移動数と、円弧ありと直線のみの切削長を表示し、スイートのインタープリタがプログラムをたどるので、円弧が膨らむ先も機械の限界で確認されます。G コードのみで、高さマップとは併用できず、ウィンドウのパラメータです。
* **DXF 図面の円弧**（`src/dxf.rs`）：`arc_fit_tolerance_mm` が 0 より大きいとき、円上にある経路の区間は `ARC` 要素、残りは `LINE` 要素として書かれます（時計回りの円弧は、DXF の円弧が反時計回りなので、終点から始点へ書かれます）。円弧のない経路は従来どおり 1 本のポリラインで、0（既定）なら図面は以前とまったく同じです。
* **プロットの円弧**（`src/hpgl.rs`）：`hpgl_arc_fit_tolerance_mm` が 0 より大きいとき（既定は 0 で、プロットは従来とまったく同じ。0.001〜0.5 mm）、円上にある経路の区間は `PD` の区間の間に `AA`（中心と角度、反時計回りが正）として書かれ、中心は他の座標と同じくプロットの範囲に対して検査されます。Bungard 機のプロットを読むプログラムで `AA` を試した例はないため、既定ではオフで、ウィンドウのパラメーターです。
* **ボロノイ方式**（`src/voronoi.rs`）：`voronoi = yes`（既定は no）にすると、銅箔の各片の周りに経路を引く代わりに、2 つの銅箔の間のすき間の中央（どの点も両方から等距離）に 1 本の経路を引きます。経路はすき間が `voronoi_max_gap_mm`（既定 1、0.05〜20）以下で、工具が入る場所にだけ引かれ、入らない場所は座標付きで一覧にされ、そこには何も引かれません。最も細い工具による開いた区間の 1 パスで、`forced_isolation` と同時にはオンにできず、両方の設定がウィンドウのパラメーターです。
* **彫刻されるシルク**（`src/silk.rs`）：`eh3d-isocam silk LAYER.gto OUT.nc` は端でつながるストロークを 1 本にまとめ、領域は縁に沿って切り、`silk_depth_mm` の深さで `silk_tool_mm` の工具で彫ります。線は工具と同じ幅で基板に切り込まれること、工具と異なる幅のストローク（`silk_width_tolerance_mm`）、省かれたスタンプパッドの数を警告します。出力は G コードか DXF 図面で、プロットは出力しません。
* **ジョブ前のレポート**（`src/report.rs`）：`eh3d-isocam report LAYER.gtl` は、パス数、経路、切削長、使用順の工具、円弧、時間、ドライランの指摘を表示し、各工具を工具庫の CSV 表（`crib_file`：エンドミルは直径、V ビットやエングレーバーはジョブの深さで切れる幅）と照合し、レイヤーのチェック（工具が入らない箇所、問題領域、設計ルール）を加えます。確認すべき点があるときは、検証未達の終了コード 2 で終わります。ウィンドウは画面なしで同じレポートとチェックを作ります（`Window::report_text`、`Window::checks_text`）。呼び出すボタンはまだありません。
* **作業をテーブルのどこに置くか**（`src/config.rs`）：`offset_x_mm` と `offset_y_mm`（既定は 0、-10000 から 10000）で、スケールと基準点の後に、すべての出力（銅箔のパス、ドリルファイルの穴、基板外周の切断）を同じ量だけ動かします。これで作業を機械のテーブルの好きな位置に置けます。オフセットでテーブルの外に出るプログラムは、機械の限界（`machine_profile`）が引き続き拒否します。

## 🧩 EH3D での役割

EH3D-ISOCAM は EH3D Fabrication Suite のプログラムの一つです。ライブラリとコマンドラインとして動作し、`--features gui` でビルドすると、スイートの他のプログラムと共通の外観のウィンドウとしても動作します。単純なファイルを読み書きするため、単独でも他のプログラムの間でも使えます。

## 🏛️ アーキテクチャ

<p align="center">
  <img src="images/architecture.svg" alt="EH3D-ISOCAM のアーキテクチャ：誰が使い、何を持ち、何に依存するか" width="100%">
</p>


このリポジトリの各部分の関係：誰が使い、何を持ち、何に依存するか。図は `docs/architecture.json` から描かれ、コードと照合されます。

## 🖼️ スクリーンショット

<p align="center">
  <img src="images/screens/isocam-window.png" alt="パスを計算した後の、サンプルレイヤーを開いたウィンドウ" width="100%">
</p>

<p align="center"><em>`examples/` のサンプルレイヤーを開き、パスを計算した後のウィンドウです。銅は金色、その周りの工具パスはオレンジ、左側にパラメータと穴あけがあります。この画像は公開済みプログラムの画像モード（`--shot`）が既定のパラメータで書き出したもので、画面でこのウィンドウを実際に使った人はまだいません。</em></p>

## ✨ 機能

* **ライブラリとコマンドライン：** `eh3d-isocam` の各コマンドはライブラリの関数なので、スイートの他のプログラムがプロセスを起動せずに呼び出せます。
* **破損入力のテスト：** 空のファイル、ゴミデータ、巨大な数値、途中で切れたファイルも与え、どれもパニックしてはいけません。
* **推測しない：** 意味のない値は、どの値かと理由を示すエラーになり、見かけだけ正しい結果にはなりません。
* **unsafe コードなし：** ライブラリとプログラムに `#![forbid(unsafe_code)]`。
* **調整した値はすべて設定です：** 人が変えたくなる値がコードに埋め込まれることはなく、不正な値は行番号つきのエラーになります。
* **単位を選べる：** 設定ファイルやコマンドラインの長さは、ミリメートル、ミル、インチで書けます。G-code はインチで書き出せ、画面表示はミルにもできます。
* **より安全なファイル：** G コードは標準のヘッダー（ジェネレーター、単位、元ファイルとその SHA-256）で始まり、実行の入力でもある出力は拒否され、32767 単位を超える座標のプロットは拒否され、`--units mm|inch` は単位のないドリルファイルの単位を与え（極小の穴で単位のないファイルはこれがないと拒否されます）、別々の線からなる外形は索引で結合するので 5 万本の線分も一瞬です。
* **出力の確認と説明:** ドリルファイルはコメントで、座標が小数点のない整数ミル(0.001インチ)であること、丸めの誤差が最大どれだけかを示します。テストは、パスのG-codeとコマンドラインのG-codeをスイートのリーダーで読み直し、警告、材料への早送り、スピンドルが止まったままの切削が1つも見つからないことを確かめます。
* **表からの基準マーク：** `--fiducials-csv FILE` はマークの組（設計 x、設計 y、測定 x、測定 y。見出し行と `#` で始まる行は除く）を読み込むので、`eh3d-vision align --isocam-args` の出力をそのまま使えます。

## 🔒 セキュリティと安全

| 脅威 | 対策 |
|---|---|
| 破損・途中切れ・空のファイル | パニックなし：テストは有効な入力をあらゆる位置で切り、ゴミデータも与えます |
| 意味のない数値（負、無限、極端に大きい） | 値を示すエラーで拒否され、もっともらしい値に丸められることはありません |
| 安全でないメモリ使用 | `forbid(unsafe_code)` の安全な Rust のみ |

**防御していないこと：** エラーなく作られた結果は、検証された結果ではありません。機械のプロファイルや上限を設定しない限り、ここには機械の限界を知るものはなく、プログラムは独立したレビューを受けていません。脆弱性は非公開で報告してください（[SECURITY.md](SECURITY.md) 参照）。

## 🔌 インターフェース

ライブラリは`eh3d_isocam`（`use eh3d_isocam::...`）、コマンドラインは`eh3d-isocam`です。各コマンドは結果を標準出力に表示し、エラーは標準エラー出力に非ゼロの終了コードで報告します。ネットワークアクセスはありません。ヘルプ（`eh3d-isocam help`）の文章は英語です。

終了コードはスイートの規約に従います。実行が成功した場合は 0、作業が失敗した場合（たとえば読めないファイル）は 1、検証に合格しなかった場合は 2、コマンドラインの使い方が誤っている場合（未知のコマンドやオプション、コマンドに必要なものが足りない場合）は 64 です。`check`、`drc`、`report`、`simulate` は、指摘がある場合に加えて、何も見つからなくてもファイルの一部を確認できなかった場合（描画されない銅、途中で切れている可能性のあるファイル、穴から除かれたスロット、動作のないプログラム）にも 2 で終了します。これは判定できない結果であり、合格ではありません。設定ファイルの `inconclusive_exit_zero = yes`（`--inconclusive-exit-zero yes`）を指定すると判定できない実行は 0 で終了しますが、出力にはその旨が表示されます。

```text
eh3d-isocam isolate LAYER.gtl OUT.nc|OUT.plt|OUT.dxf  paths round the copper (G-code, HP-GL for a .plt, DXF for a .dxf)
eh3d-isocam check LAYER.gtl                      places where the tool does not fit between pieces of copper
eh3d-isocam info LAYER.gtl                       passes, paths each way round, travel through the air
eh3d-isocam preview LAYER.gtl [OUT.svg|OUT.txt]    the passes drawn over the copper, as SVG or text
eh3d-isocam drc LAYER.gtl [--drills F.ncd]       design rules, with the place of every finding
eh3d-isocam drills IN.ncd OUT.ncd|OUT.plt [--align]  read, turn over, panel and add alignment holes; .plt = a pen per drill
eh3d-isocam route OUTLINE OUT.plt|OUT.ncd        path of the tool round the board
eh3d-isocam rubout-area OUT.nc|OUT.plt|OUT.dxf [LAYER.gtl] --area X0,Y0,X1,Y1|--contour FILE  parallel lines of a tool that clear an area or fill closed paths, cut to the copper of LAYER
eh3d-isocam kind FILE...                        say what kind of file each one is (Gerber, old-style Gerber, Excellon, HP-GL, DXF)
eh3d-isocam mask COPPER.gtl OUT.gts [--mask-layer F] openings of the solder mask, from the mask layer or the pads
eh3d-isocam config                               every setting with its default, as a file
eh3d-isocam [gui] [LAYER.gtl]                    the window (a build with --features gui); with no arguments it opens
eh3d-isocam gui [LAYER.gtl] --shot OUT.png [--size WxH] [--theme forge|dark|light] [--wait N] [--lang CODE] [--replace]   a picture of the window
options: --config FILE  --outline FILE  --drills FILE  --force  and every setting by its name (--fine-tool-mm 0.15, --fine-tool-mm 8mil, --forced-isolation yes, --fiducial "0,0,0.1,0.05")
old-style Gerber (no format statement): --apertures FILE  --gerber-format 2.3  --gerber-zeros leading|trailing  --gerber-units inch|mm  --aperture-units mil|mm|inch
drill and routing files: --excellon-format auto|2.4   (2.4 = two digits before the point, four after)
drill files: --drill-format mils|inch-2.4-tz|inch-2.4-lz|metric-3.3-tz|metric-3.3-lz   (数値書式を宣言していないドリルファイルは、指定がなければ拒否されます)
tools from the crib: --crib FILE  --crib-fine N  --crib-coarse N  --crib-route N  --crib-fine-width-mm W   (N = the number of the tool in the table of eh3d-tools; 0 = keep the setting; W = the width the V-bit is to cut, the depth follows)
machine limits: --machine-profile none|ccd-mtc|ccd2-mtc  --machine-x-mm N  --machine-y-mm N  --machine-margin-mm N  --machine-max-depth-mm N  --machine-max-rpm N   (0 = not checked)
dry run of a program: eh3d-isocam simulate PROGRAM.nc [--rapid-mm-min N]   (time, box, deepest cut, findings with their lines; exit code 2 on any finding)
depth and surface: --depth-step-mm N  --height-map FILE  --heightmap-ref-x-mm N  --heightmap-ref-y-mm N  --heightmap-max-segment-mm N  --heightmap-max-range-mm N  --heightmap-extrapolate-edge yes|no   (the map is the text file of EH3D-AUTOLEVEL)
drill order: --drill-order file|nearest|optimized   (the holes of each tool in a short path from --start-x-mm and --start-y-mm; file keeps the order of the file)
clearing an area: --rubout-style lines|rings  --rubout-ring-order outside-in|inside-out  --rubout-overlap N  --rubout-lines-tool-mm N   (rings follow the edge inwards, never cut to a layer; the paths are checked against the machine table first)
work on the table: --offset-x-mm N  --offset-y-mm N   (every output is moved by this much, after the scale and the reference points; the machine limits still apply)
```

```text
EH3D-ISOCAM/
├── src/
│   ├── arcs.rs                                  短い移動の連なりに許容差内で当てはめる円弧
│   ├── board.rs                                 コマンドラインとウィンドウが共有する処理
│   ├── browse.rs                                ファイルを開くウィンドウのファイル一覧
│   ├── clearing.rs                              リングでの領域除去：指定した順序で、領域の内側を切削
│   ├── config.rs                                調整可能な値はすべて設定ファイルから
│   ├── corners.rs                               外形の角の丸め、小さな切り抜きの除外
│   ├── crib.rs                                  工具庫の工具と、それぞれの切削幅
│   ├── draw.rs                                  ウィンドウが描くもの：図形と領域の三角形
│   ├── drill.rs                                 穴と基板外形の読み書き
│   ├── dxf.rs                                   パスを DXF 図面として出力
│   ├── eh3dfile.rs                              .eh3d プロジェクト：ジョブの銅を読み、プログラムは自分のブランチに保存
│   ├── filetype.rs                              入力ファイルの種類の判別
│   ├── gcode.rs                                 パスをGコードに
│   ├── gui.rs                                   ウィンドウ（egui、gui 機能）：状態を描き、操作を伝える
│   ├── heightmap.rs                             EH3D-AUTOLEVEL のファイルから読むテーブルの高さマップ
│   ├── hpgl.rs                                  パスをHP-GLプロットファイルに
│   ├── lang.rs                                  ウィンドウの文言（8言語）
│   ├── layers.rs                                マスクのパッドと基板外形（コピーとブロックをすべて配置）
│   ├── machine.rs                               機械のテーブル・余白・深さと回転数の上限、およびそれらに対するプログラムの検査
│   ├── lib.rs                                   ライブラリ：各コマンドが使うもの
│   ├── main.rs                                  コマンドライン
│   ├── preview.rs                               パスを SVG またはテキストで描画
│   ├── report.rs                                ジョブ前のレポート、工具庫との照合、チェック
│   ├── shot.rs                                  ウィンドウの画像モード（--shot）：画面なしで読み取り・検証される引数
│   ├── silk.rs                                  彫刻されるシルク層：ストロークを連結し、領域は縁に沿って切断
│   ├── simulate.rs                              G-code プログラムの空運転：時間、動く範囲、最も深い切削、8言語の指摘
│   ├── toolpath.rs                              画像用のプログラムの工具経路：早送り、下降、深さ別の切削
│   ├── viewport.rs                              画像の拡大縮小と移動（単純な数値）
│   ├── voronoi.rs                               ボロノイ方式：すき間の中央を通る経路
│   └── window.rs                                画面なしのウィンドウの状態：レイヤー、パラメーター、パス、書き出し、ステータス
├── tests/
│   ├── fuzz.rs                                  固定シードのテスト：壊れたファイル、途中切れ、異常な数値
│   ├── gerber_paths.rs                          繰り返し・ブロック・マクロでの外形、マスク、シルクのテスト
│   ├── advanced.rs                              強制アイソレーション・補正・マスク・単位・プレビュー
│   ├── cli_reading.rs                           ファイル読み込みのテスト：サイズ上限、UTF-8以外のテキスト、コード別の通知
│   ├── crib.rs                                  工具庫から取る工具のテスト
│   ├── dxf_arcs.rs                              円弧付き DXF 図面のテスト
│   ├── hpgl_arcs.rs                             プロットの円弧のテスト
│   ├── voronoi.rs                               ボロノイ方式のテスト
│   ├── curve_paths.rs                           経路に当てはめた円弧のテスト
│   ├── depth_and_levelling.rs                   深さの段階と高さマップに沿った切削のテスト
│   ├── excellon_format.rs                       ドリルファイルの座標の 2.4 形式のテスト
│   ├── files.rs                                 ドリル・外形ファイルのテスト
│   ├── isocam.rs                                ライブラリとコマンドラインのテスト
│   ├── job_report.rs                            ジョブ前レポートと工具庫照合のテスト
│   ├── job_safety.rs                            機械の限界と空運転のテスト
│   ├── kinds.rs                                 パッド許容差・輪郭塗り・ファイル種別・ペン・DXF
│   ├── layout.rs                                両面・パネル・ルール・コマンドラインのテスト
│   ├── multi.rs                                 工具・残り銅・向き・順序・設定のテスト
│   ├── problems.rs                              問題箇所・許容差・位置合わせ穴のテスト
│   ├── silkscreen.rs                            彫刻シルクのテスト
│   ├── readme.rs                                READMEとrunスクリプトが約束する内容を実行するテスト
│   ├── window_checks.rs                         ウィンドウ内のチェックとレポートのテスト
│   ├── window_cli.rs                            gui 機能なしのビルドがコマンドラインのままであることのテスト
│   ├── reqs.rs                                  要件一覧のテスト
│   └── project.rs                               プロジェクトのテスト：ブランチ、古さ、コマンドライン、ウィンドウ
├── examples/
│   ├── crib.csv                                 --crib を試すための工具庫のサンプル（CSV）
│   ├── isocam.cfg                               すべての設定と既定値（コピーして変更用）
│   └── sample.gtl                               試すためのサンプル
├── docs/
│   ├── architecture.json                        アーキテクチャ図のデータ
│   ├── NOT_YET.md                               このバージョンに含めない良いアイデアとその理由、再検討の時期
│   ├── REQUIREMENTS.md                          要件の一覧：それぞれの状態、証拠、テスト
│   ├── SCOPE.md                                 目的、行わないこと、決して判断しないこと
│   ├── STATUS.md                                存在するもの、足りないもの、未決のこと
│   └── structure.json                           構成図のデータ
├── tools/                                       CI と README のチェック、図のツール
├── images/                                      バナー、ウィンドウのスクリーンショット、アーキテクチャと構成の図
├── .github/                                     CI とリリースのワークフロー、Issue と PR のテンプレート
├── eh3d.project.json                            マニフェスト：バージョン、役割、成熟度、ビルドコマンド
├── Cargo.toml Cargo.lock                        ワークスペースと固定された依存関係
├── rust-toolchain.toml                          固定されたRustツールチェーン
├── CHANGELOG.md                                 各バージョンの変更点
├── AGENTS.md                                    リポジトリを変更する人のための規則
├── SECURITY.md SUPPORT.md                       脆弱性の報告方法と問い合わせ先
└── CONTRIBUTING.md CODE_OF_CONDUCT.md LICENSE   貢献方法、行動規範、ライセンス
```

**スイートのプロジェクト。** `.eh3d` ファイルはプログラムごとに 1 つのブランチを持ちます。`project info FILE.eh3d` はジョブ（`.eh3dproj` パッケージである `manufacturing/` ブランチ）のレイヤーと、プロジェクトに保存されたプログラムを表示します。`project isolate FILE.eh3d [--layer NAME] [--plt]` はジョブの各銅レイヤー（または指定したもの）を、`isolate` と同じオプションと同じ拒否条件で絶縁加工し、レイヤーのコピーと元のブランチの内容とともに `isocam/` ブランチだけに保存します。後でジョブが変わると、`project info` はプログラムが古いと知らせ、終了コード 2 で終わります。ウィンドウでは、ドロップした `.eh3d` がジョブの銅レイヤーを開き（一覧から選びます）、プログラムをプロジェクトに保存できます。保存するとプロジェクトまたはそのブランチの署名が削除される場合、ウィンドウは先に確認し、同意がなければ何も書き込みません。ウィンドウで開くか保存した後に別のプログラムが保存したプロジェクトは上書きしません（確認の表示中に保存された場合も同じです）。そのことを知らせ、プロジェクトを読み直す（ジョブに同じレイヤーがあればそのレイヤーで）、プログラムを入れたコピーを別の名前で保存する、または閉じるかを選べます。コマンド `project isolate` も同じように確認します。プログラムの作成中に別のプログラムがプロジェクトを保存した場合、上書きは一切行いません。

## ⚙️ 設定

調整できる値はすべて既定値のある設定です。細い工具と太い工具の直径・パス数・ステップオーバー、残り銅の除去、深さ・送り・回転数、向き、出発点、各経路の開始点と順序、基板を切り抜く工具、位置合わせ穴、ミラー・回転・パネル、設計ルールが含まれます。`eh3d-isocam config`はそれらをすべてファイルとして出力します（`examples/isocam.cfg`がそのファイルです）。`--config ファイル`で読み込み、どの設定も同名のオプション（`--fine-tool-mm 0.15`）でコマンドラインから指定でき、ファイルより優先されます。意味のない値は行番号つきのエラーになります。固定の上限はコード内の名前つき定数で、テストで確認されています。強制アイソレーション、軽い経路、スケールと基準点、ソルダーマスクの余白、単位、テキストプレビューの幅も設定です。 ドリルファイルの座標形式（`excellon_format`：`auto` または `2.4`）も設定です。

**サーバーモード。** `--to-server` は、`isolate`、`drills`、`route`、`mask`、`rubout-area` が書き出すファイル（G コード、HP-GL、DXF、ドリルファイル）と `simulate` のレポートを、作成に使ったコマンドと主な値とともにアーティファクトとして EH3D サーバーに保存し、スイートの他のプログラムがそこで見つけられるようにします。 接続はスイート共通のクライアント（EH3D-COMMON の `eh3d-serverclient`）で、設定ファイルのキーは次のとおりです: `server_address`（`host:port`、空ならオフ）、`server_token`（書き込み専用で表示されません）、`server_machine`、`server_timeout_s`（1〜120、既定 15）、`server_retries`（0〜5、既定 2）、`server_mdns`（既定 `off`）、`server_max_answer_mib`（1〜256、既定 8）。サーバーの拒否はコードに基づき、システムの言語で説明されます。`eh3d-isocam server status --config FILE` は設定（トークンは `***`）とサーバーの応答を表示します。アドレスがなければ何も送信されず、ローカルの作業がサーバーに依存することはありません。

## 🚀 クイックスタート

安定版の Rust ツールチェーン（1.89 以降）が必要です。

```bash
cargo build --release
cargo test
cargo run --release -- isolate examples/sample.gtl examples/sample.nc --passes 2
cargo run --release --features gui   # the window
cargo run --release --features gui -- --shot screen.png examples/sample.gtl   # a picture of the window
```

手動で開かずにウィンドウの画像を撮るには、`--shot FILE.png` を付けて実行します（`--size WxH`, `--theme forge|dark|light`, `--wait N`, `--lang CODE`, `--open FILE`, `--replace` も使えます）。指定のサイズで開き、PNG を保存し、設定は保持せず、自動で閉じます（終了コードは、ファイルを書き込めたら 0、書けなければ 1、引数が誤りなら 2）。

## 🧪 テスト

テストは 672 件あります（`cargo test`、CI では Windows と Linux で実行）。通常ケース、境界ケース、破損入力を確認し、空のファイル、ゴミデータ、途中で切れたファイルでもパニックしません。CI は `cargo fmt --check`、警告をエラーにした `cargo clippy`、`python -I tools/ci_validate.py` も実行します。

## 🏗️ ビルドとリリース

バージョンは `Cargo.toml` と `eh3d.project.json` にあり、各バージョンは [CHANGELOG.md](CHANGELOG.md) に項目があります。`build.bat` / `build.sh` でビルド、`test.bat` / `test.sh` でテスト、`run.bat` / `run.sh` でサンプル実行します。リリースは GitHub で公開されます。

### ダウンロード

各バージョンには、Windows（64 ビットと 32 ビット）、Linux（64 ビット）、macOS（Apple silicon と Intel）向けの、ウィンドウ付きのプログラムが `<名前>-<バージョン>-<システム>.zip`（Windows）または `.tar.gz` として含まれ、プログラム、ライセンス、README、アイコン、サンプルが入っています。ファイルは GitHub Actions でビルドされ、`SHA256SUMS` に記載され、EH3D の鍵で署名されています。ダウンロードを確認するには、隣にある `.sha256` ファイルとハッシュを比較し（`sha256sum -c`）、隣にある `.sig` ファイルで署名を確認します（`ssh-keygen -Y verify`）。

## 📂 リポジトリの構成

<p align="center">
  <img src="images/repository-structure.svg" alt="EH3D-ISOCAM のリポジトリ構成" width="100%">
</p>

<details>
<summary>ツリーのテキスト版</summary>

```text
EH3D-ISOCAM/
├── src/
│   ├── arcs.rs                                  短い移動の連なりに許容差内で当てはめる円弧
│   ├── board.rs                                 コマンドラインとウィンドウが共有する処理
│   ├── browse.rs                                ファイルを開くウィンドウのファイル一覧
│   ├── clearing.rs                              リングでの領域除去：指定した順序で、領域の内側を切削
│   ├── config.rs                                調整可能な値はすべて設定ファイルから
│   ├── corners.rs                               外形の角の丸め、小さな切り抜きの除外
│   ├── crib.rs                                  工具庫の工具と、それぞれの切削幅
│   ├── draw.rs                                  ウィンドウが描くもの：図形と領域の三角形
│   ├── drill.rs                                 穴と基板外形の読み書き
│   ├── dxf.rs                                   パスを DXF 図面として出力
│   ├── eh3dfile.rs                              .eh3d プロジェクト：ジョブの銅を読み、プログラムは自分のブランチに保存
│   ├── filetype.rs                              入力ファイルの種類の判別
│   ├── gcode.rs                                 パスをGコードに
│   ├── gui.rs                                   ウィンドウ（egui、gui 機能）：状態を描き、操作を伝える
│   ├── heightmap.rs                             EH3D-AUTOLEVEL のファイルから読むテーブルの高さマップ
│   ├── hpgl.rs                                  パスをHP-GLプロットファイルに
│   ├── lang.rs                                  ウィンドウの文言（8言語）
│   ├── layers.rs                                マスクのパッドと基板外形（コピーとブロックをすべて配置）
│   ├── machine.rs                               機械のテーブル・余白・深さと回転数の上限、およびそれらに対するプログラムの検査
│   ├── lib.rs                                   ライブラリ：各コマンドが使うもの
│   ├── main.rs                                  コマンドライン
│   ├── preview.rs                               パスを SVG またはテキストで描画
│   ├── report.rs                                ジョブ前のレポート、工具庫との照合、チェック
│   ├── shot.rs                                  ウィンドウの画像モード（--shot）：画面なしで読み取り・検証される引数
│   ├── silk.rs                                  彫刻されるシルク層：ストロークを連結し、領域は縁に沿って切断
│   ├── simulate.rs                              G-code プログラムの空運転：時間、動く範囲、最も深い切削、8言語の指摘
│   ├── toolpath.rs                              画像用のプログラムの工具経路：早送り、下降、深さ別の切削
│   ├── viewport.rs                              画像の拡大縮小と移動（単純な数値）
│   ├── voronoi.rs                               ボロノイ方式：すき間の中央を通る経路
│   └── window.rs                                画面なしのウィンドウの状態：レイヤー、パラメーター、パス、書き出し、ステータス
├── tests/
│   ├── fuzz.rs                                  固定シードのテスト：壊れたファイル、途中切れ、異常な数値
│   ├── gerber_paths.rs                          繰り返し・ブロック・マクロでの外形、マスク、シルクのテスト
│   ├── advanced.rs                              強制アイソレーション・補正・マスク・単位・プレビュー
│   ├── cli_reading.rs                           ファイル読み込みのテスト：サイズ上限、UTF-8以外のテキスト、コード別の通知
│   ├── crib.rs                                  工具庫から取る工具のテスト
│   ├── dxf_arcs.rs                              円弧付き DXF 図面のテスト
│   ├── hpgl_arcs.rs                             プロットの円弧のテスト
│   ├── voronoi.rs                               ボロノイ方式のテスト
│   ├── curve_paths.rs                           経路に当てはめた円弧のテスト
│   ├── depth_and_levelling.rs                   深さの段階と高さマップに沿った切削のテスト
│   ├── excellon_format.rs                       ドリルファイルの座標の 2.4 形式のテスト
│   ├── files.rs                                 ドリル・外形ファイルのテスト
│   ├── isocam.rs                                ライブラリとコマンドラインのテスト
│   ├── job_report.rs                            ジョブ前レポートと工具庫照合のテスト
│   ├── job_safety.rs                            機械の限界と空運転のテスト
│   ├── kinds.rs                                 パッド許容差・輪郭塗り・ファイル種別・ペン・DXF
│   ├── layout.rs                                両面・パネル・ルール・コマンドラインのテスト
│   ├── multi.rs                                 工具・残り銅・向き・順序・設定のテスト
│   ├── problems.rs                              問題箇所・許容差・位置合わせ穴のテスト
│   ├── silkscreen.rs                            彫刻シルクのテスト
│   ├── readme.rs                                READMEとrunスクリプトが約束する内容を実行するテスト
│   ├── window_checks.rs                         ウィンドウ内のチェックとレポートのテスト
│   ├── window_cli.rs                            gui 機能なしのビルドがコマンドラインのままであることのテスト
│   ├── reqs.rs                                  要件一覧のテスト
│   └── project.rs                               プロジェクトのテスト：ブランチ、古さ、コマンドライン、ウィンドウ
├── examples/
│   ├── crib.csv                                 --crib を試すための工具庫のサンプル（CSV）
│   ├── isocam.cfg                               すべての設定と既定値（コピーして変更用）
│   └── sample.gtl                               試すためのサンプル
├── docs/
│   ├── architecture.json                        アーキテクチャ図のデータ
│   ├── NOT_YET.md                               このバージョンに含めない良いアイデアとその理由、再検討の時期
│   ├── REQUIREMENTS.md                          要件の一覧：それぞれの状態、証拠、テスト
│   ├── SCOPE.md                                 目的、行わないこと、決して判断しないこと
│   ├── STATUS.md                                存在するもの、足りないもの、未決のこと
│   └── structure.json                           構成図のデータ
├── tools/                                       CI と README のチェック、図のツール
├── images/                                      バナー、ウィンドウのスクリーンショット、アーキテクチャと構成の図
├── .github/                                     CI とリリースのワークフロー、Issue と PR のテンプレート
├── eh3d.project.json                            マニフェスト：バージョン、役割、成熟度、ビルドコマンド
├── Cargo.toml Cargo.lock                        ワークスペースと固定された依存関係
├── rust-toolchain.toml                          固定されたRustツールチェーン
├── CHANGELOG.md                                 各バージョンの変更点
├── AGENTS.md                                    リポジトリを変更する人のための規則
├── SECURITY.md SUPPORT.md                       脆弱性の報告方法と問い合わせ先
└── CONTRIBUTING.md CODE_OF_CONDUCT.md LICENSE   貢献方法、行動規範、ライセンス
```

</details>

## 🗺️ ロードマップと既知の制限

**現時点で分かっている制限**

* ウィンドウは画面でまだ確認しておらず、表示するパラメーター以外は既定の設定を使い、`check`、`drc`、`info`、`preview`、`rubout-area` の各コマンドには対応していません。これらはコマンドラインで行います。
* 実機でも実際のファイル群でも試しておらず、独立したレビューも受けていません。
* 経路の精度は半セル分で、曲線そのものではありません。ボロノイ方式は合成トラックでしか試していません。強制経路では、隙間より太い工具が両側の銅に触れます。基準点による補正は経路を動かしますが、工具のオフセット量は変わりません。スケールは基板の中心を基準にします。シルク層はなく、この経路で基板を削った例もありません。
* ソルダーマスクは描かれたとおりのパッド（マクロやブロックアパーチャの図形を含むすべてのフラッシュ）に従い、配線は覆われたままで、負の余白は領域を縮めません。
* 残り銅の除去は銅から離れた位置での太い工具1本の輪によるもので、その工具より狭い場所には銅が残り、基板の縁には沿いません。
* 細い工具のために省く区間は2セル分の余裕を持つグリッドで判断され、切り残すより二重に切ることを選びます。
* ドリルファイルは整数ミルで書き出されます（Bungardプログラムの慣例）。単位のない直径`T1C0.8`は0.2以上ならミリメートル、それ未満ならインチとして読みます。長穴やルーティング経路を含むファイルでは、それらを注記つきで除外します。書き出したファイルはこのスイートの読み取り器でしか読み戻しておらず、他のプログラムや機械では確認していません。
* 設計ルールは角形パッドの角を丸めず、銅と基板の縁やソルダーマスクとの関係は確認しません。リングの確認はGerberレイヤーに描かれたパッドをそのまま使います。
* 工具庫の工具は JSON ファイルではなく CSV 表から読み、ウィンドウは工具庫を使いません。V ビットの幅は角度、深さ、手で設定した先端の平らな幅から計算した値で、測定したものではありません。

**次のステップ**

* ウィンドウを画面で確認し、コマンドラインの確認（`check`、`drc`、プレビュー）もウィンドウで行えるようにする。
* ボロノイ方式と基準点による補正を、実際に切削した基板とカメラの実測値と比較する。
* シルク層。
* 実際に削った基板と経路を比較し、実際のファイルやスイートの他のプログラムで試す。

## 🌍 言語

README とテキストは、英語、スペイン語、フランス語、イタリア語、ドイツ語、中国語、日本語、ヨーロッパポルトガル語で提供されています。

## 🔗 関連プロジェクト

* [EH3D-CORE-LIBS](https://github.com/JuanenRac/EH3D-CORE-LIBS): Gerber、Excellon、G コードのリーダー
* [EH3D-COMMON](https://github.com/JuanenRac/EH3D-COMMON): Bungardマシンのファイル形式：ドリル・プロット・外形ファイル
* [EH3D-GERBERVIEWER](https://github.com/JuanenRac/EH3D-GERBERVIEWER): Gerber レイヤー ビューアー
* [EH3D-TOOL-MANAGER](https://github.com/JuanenRac/EH3D-TOOL-MANAGER): CAM プログラム共通の工具庫
* [EH3D-CAM-DEBUGGER](https://github.com/JuanenRac/EH3D-CAM-DEBUGGER): 機械に届く前の G コード検査
* [EH3D-AUTOLEVEL](https://github.com/JuanenRac/EH3D-AUTOLEVEL): 高さマップと G コードの補正
* [EH3D-VISION-STUDIO](https://github.com/JuanenRac/EH3D-VISION-STUDIO): カメラ、基準マーク、検査

## 📚 ドキュメント

* [変更履歴](CHANGELOG.md)
* [スコープ](docs/SCOPE.md)： このプログラムの目的、行わないこと、決して判断しないこと。
* [要件](docs/REQUIREMENTS.md)： 機能の一覧、それぞれの状態、それを示すテスト。
* [状況](docs/STATUS.md)： 存在するもの、足りないもの、まだ未決のこと。
* [まだ対象外](docs/NOT_YET.md)： このバージョンに含めなかった良いアイデア。
* [リポジトリ変更の規則](AGENTS.md)： リポジトリを変更する人のための規則。
* [アーキテクチャと構成のデータ](docs/architecture.json)：2 枚の図を描くためのデータ。

## 🤝 コントリビュートとコミュニティ

* プルリクエストの前に `cargo fmt --check`、`cargo clippy --all-targets -- -D warnings`、`cargo test`、`python -I tools/ci_validate.py` を実行し、すべて通してください。[CONTRIBUTING.md](CONTRIBUTING.md) と[行動規範](CODE_OF_CONDUCT.md)を参照。
* README は 8 言語あります。文章の変更は 8 ファイルすべてで行い、2 枚の図は `tools/make_architecture.py` と `tools/make_structure.py` が `docs/architecture.json` と `docs/structure.json` から描きます。
* 脆弱性は非公開で報告してください：[SECURITY.md](SECURITY.md)。質問・提案・報告：electrohobby3d@gmail.com（[SUPPORT.md](SUPPORT.md)）。

## 👤 作者

**JuanenRac (Electro Hobby 3D)** · electrohobby3d@gmail.com

## 📜 ライセンス

ソフトウェア：GPL-3.0-or-later。[LICENSE](LICENSE) を参照。スイートのハードウェア設計には CERN OHL-S を使います。
