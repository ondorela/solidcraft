<p align="center">
  <img src="assets/icons/app/linux/exports/hicolor/256x256/apps/io.tangencylabs.solidcraft.png" width="96" height="96" alt="SolidCraft" />
</p>

<h1 align="center">SolidCraft</h1>

<p align="center"><a href="README.en.md">English</a> | 日本語</p>

> このページは、ondorela/solidcraftで独自に管理するREADMEの日本語訳です。本家による公式翻訳ではありません。翻訳元は[英語版README](README.en.md)です。リンク先の配布物・公式サイトは、特記がない限り本家のものです。

<p align="center">
  <strong>純粋なRustで開発された、オープンソースのパラメトリック3D CADアプリケーション。</strong><br />
  スケッチと拘束からソリッドを作成し、パラメトリックなフィーチャータイムラインで管理できます。寸法を変更するとモデルが再構築されます。デスクトップでもブラウザーでも動作し、内蔵MCPサーバーを通じてAIエージェントがモデリングすることもできます。
</p>

<div align="center">

[![Download for Windows][badge-windows]][windows-msi]
[![Download for Apple silicon Macs][badge-macos]][macos-dmg]
[![Download for Intel Macs][badge-macos-intel]][macos-intel-dmg]
[![Download for Linux][badge-linux]][linux-appimage]
[![Download Snap package][badge-snap]][snap-install]
[![Try it in your browser][badge-web]][web-app]

</div>

<p align="center">
  <a href="https://solidcraft.io">公式サイト</a> ·
  <a href="https://solidcraft.io/download">ダウンロード</a> ·
  <a href="https://solidcraft.io/app">ブラウザーで試す</a> ·
  <a href="https://docs.solidcraft.io/">ドキュメント</a> ·
  <a href="https://www.blacksmith.sh"><img src="https://img.shields.io/badge/CI-Blacksmith-000000?logo=githubactions&logoColor=white" alt="CI powered by Blacksmith" /></a>
  <a href="https://discord.gg/FtU4NQNVDH">Discord</a> ·
  <a href="https://github.com/tangency-labs/solidcore">SolidCore</a>
</p>

<p align="center">
  <a href="https://github.com/tangency-labs/solidcraft/actions/workflows/ci.yml?query=branch%3Amain"><img src="https://github.com/tangency-labs/solidcraft/actions/workflows/ci.yml/badge.svg?branch=main" alt="CI" /></a>
  <a href="https://github.com/tangency-labs/solidcraft/releases/latest"><img src="https://img.shields.io/github/v/release/tangency-labs/solidcraft?label=release" alt="Latest release" /></a>
  <a href="https://github.com/tangency-labs/solidcraft/releases"><img src="https://img.shields.io/endpoint?url=https://solidcraft.io/badges/downloads.json" alt="Downloads" /></a>
  <a href="#licence"><img src="https://img.shields.io/badge/licence-MIT%20OR%20Apache--2.0-67ac09" alt="Licence: MIT OR Apache-2.0" /></a>
  <a href="https://discord.gg/FtU4NQNVDH"><img src="https://img.shields.io/badge/Discord-join-5865F2?logo=discord&logoColor=white" alt="Discord" /></a>
  <a href="https://remade.wiki/projects/solidcraft/"><img src="https://remade.wiki/badges/listed-on-remade-classic.svg" alt="Listed on Remade" /></a>
  <a href="https://github.com/tangency-labs/solidcraft/stargazers"><img src="https://img.shields.io/github/stars/tangency-labs/solidcraft?style=flat" alt="Stars" /></a>
</p>

<p align="center">
  <a href="https://trendshift.io/repositories/296178?utm_source=trendshift-badge&utm_medium=badge&utm_campaign=badge-trendshift-296178" target="_blank" rel="noopener noreferrer"><img src="https://trendshift.io/api/badge/trendshift/repositories/296178/daily" alt="tangency-labs%2Fsolidcraft | Trendshift" width="250" height="55"/></a>
  <a href="https://trendshift.io/repositories/296178?utm_source=trendshift-badge&utm_medium=badge&utm_campaign=badge-trendshift-296178" target="_blank" rel="noopener noreferrer"><img src="https://trendshift.io/api/badge/trendshift/repositories/296178/daily?language=Rust" alt="tangency-labs%2Fsolidcraft | Trendshift (Rust)" width="250" height="55"/></a>
</p>

![SolidCraftでRaspberry Pi 4のケースを作成するデモ](docs/screenshots/demo.gif)

*空の設計からRaspberry Pi 4のケースを作成。基板のパラメーターで寸法を設定したスケッチ、押し出し、フィレット、シェル、1回の選択での縁の丸め、58 × 49 mmの取り付け穴に合わせたM2.5スタンドオフのパターン、ポート穴、通気スリット、DejaVu Sans Boldによる「Pi 4」の刻印、設計内で定義したPETG材料とプロパティでの質量表示を示します。最後にパラメーターで高さを24 → 32 mmに変更すると、全体が再構築されます。待ち時間を除いた6倍速再生です。[動画全編](https://github.com/tangency-labs/solidcraft/raw/refs/heads/main/docs/screenshots/demo.mp4)。[デモスクリプト](examples/demo/record_ui.sh)で収録。*

## このフォーク独自のもの

[ondorela/solidcraft](https://github.com/ondorela/solidcraft) は [tangency-labs/solidcraft](https://github.com/tangency-labs/solidcraft) のフォークです。本家に次の変更を加えています。いずれもプラグイン ホストの拡張で、主に CAM プラグイン（[FreeCAM](https://github.com/ondorela/FreeCAM) の SolidCraft 用プラグイン）のためのものです。本家にはありません。上の「ダウンロード」のリンク先は本家の配布物で、これらの変更は含まれません。使うにはこのリポジトリからビルドしてください。

| 変更 | 内容 |
|---|---|
| 正確な面の問い合わせ（`geom.face_sample`、`geom.closest_points`、`geom.mesh`） | プラグインが B-rep の面を点・法線で標本化し、最近点を求め、面ごとの三角形分割を得られます。`geom.mesh` は面の絞り込み（`faces`）と、各三角形の面（`with_faces`）に対応します。 |
| ビューポートのオーバーレイ（`view.overlay`） | プラグインが線や点（工具経路など）を 3D ビューに重ねて描けます。モデル計算の結果を取り込んでもオーバーレイは残り、別の設計を開くと消えます。 |
| オーバーレイの塗りと視点の移動 | `view.overlay` に、半透明の三角形（`triangles`: 色・不透明度・モデルを透かして描くか）と、指定した箱へ視点を寄せる `frame`（選択への Fit と同じ動き）を足しました。FreeCAM が削り残しの場所を着色し、一覧の行を選ぶとそこを拡大するのに使います。1 つのプラグインのレイヤー数の上限も 16 から 32 にしました。 |
| `files.write-file` の上限 256 MiB | 1 回の書き込みの上限を、本家の 1 MiB からエクスポート ファイルと同じ 256 MiB にしました。追記の手段がないため、数 MiB になる NC プログラムを書き出すのに必要です。 |
| パネル プラグインからのホスト問い合わせ（`host@0.1`） | パネルを持つプラグインも、読み取り専用のホスト問い合わせを使えます。 |
| プラグインの翻訳（`extensions.translations`）と表示言語の問い合わせ（`craft:host/locale`） | マニフェストに言語ごとの訳語を持たせ、リボン・メニュー・フォーム・パネルの文言をアプリの表示言語で表示します。プラグインはアプリの表示言語を問い合わせて、自分のメッセージも合わせられます。 |
| エントリ数の上限 48 | 1 つのプラグインが宣言できるエントリ（コマンド）を、本家の 32 から 48 にしました。パネルのボタンはそれぞれ 1 つのエントリなので、CAM プラグインのように操作の多いプラグインに必要です。 |
| 同梱プログラムの起動（`plugin.run-program`） | プラグインのパッケージに含めたネイティブ プログラム（例: FreeCAM の削り取りアニメーション ビューア）を、コマンドから起動できます。プログラムはサンドボックスの外でユーザーの権限で動くため、マニフェストの `runtime.permissions.programs` にファイルの SHA-256 を書き、インストール時にユーザーが承認したものだけを起動します。起動のたびにファイルのハッシュを確かめ、引数はプラグインに許可したフォルダ内のファイル 1 つに限ります。プログラムはプラグインの実行が成功して書き込みが確定した後に起動します（失敗した実行では起動しません。1 回の実行で 4 つまで）。承認していないプログラムは、その名前と対処（再インストールして許可）を示して拒否します。読み取りエントリ、設計変更のリスナー、ワークスペース フックからは起動できません。 |
| 設計を変えた実行が開くフォーム | プラグインの実行が設計を変更し、続けてフォームを開くよう求めたとき、そのフォームを実行後の設計に対して照合します（本家は実行前の設計に対して照合するため、「設計が変更されました」と出て、最初の適用は入力の再確認だけになります）。フォームの値はプラグインが変更後の設計で用意したものだからです。変更を確定した時点のリビジョンを返信に付け（`forms_revision`）、それ以後に設計がさらに変わっていれば、これまでどおり再確認を求めます。FreeCAM の「溝を広げる」の後に開く「すべての工程を計算」が、1 回の適用で動くようにするためです。 |
| プラグイン実行の計算量の数え方 | プラグインを実行するときの計算量（fuel）は、インスタンスを作り終えた時点から数えます（本家はインスタンス作成でランタイムが消費する分も含めます。これはモジュールのデータ量 1 バイトあたりほぼ 1 で、プラグインの処理ではありません）。作成直後に実行の予算まで補充し、作成そのものも同じ予算の範囲で行います。238 KB の文字列と表を持つ FreeCAM では、設計リスナーの固定予算 1,000,000 のうち 241,696 が、最初の命令より前に消費されていました。 |

詳しい使い方は [docs/plugins.md](docs/plugins.md) にあります。

## ダウンロード

- **Windows:** [インストーラー][windows-msi]。
- **macOS:** [Apple silicon][macos-dmg] または [Intel][macos-intel-dmg] Mac 用のディスクイメージ。
- **Linux:** [AppImage][linux-appimage] または [Snapパッケージ][linux-snap]（ARM64を含む[インストール手順][snap-install]）。
- **Web:** インストールせずに[ブラウザーで試す][web-app]。

ARM64版、32ビット版、ポータブルZIP、.deb、.rpm、Flatpakなどは[ダウンロードページ](docs/downloads.md)にあります。
macOSアプリはDeveloper IDで署名され、Appleの公証を受けています。Windows版は現時点では未署名です（[コード署名とプライバシー](https://docs.solidcraft.io/code-signing-policy.html)）。
SmartScreenの警告が表示された場合は、**詳細情報**、**実行**の順に選びます。
SolidCraft 0.11〜0.14では、一度手動でダウンロードしてください。[更新方法](https://docs.solidcraft.io/guide/updates.html#updating-from-011-to-014)を参照してください。
Windowsで0.53以前を使用している場合も、MSIまたはポータブルZIPを一度手動でダウンロードしてください。
0.58.0から単体のx64 EXEは公開されなくなったため、アプリ内更新を完了できません。0.54以降では通常どおりアプリ内で更新できます。

## 利用できる機能

開発初期の段階ですが、簡単な部品の作成に使えます。公開リファレンス部品76個のうち75個で、体積・面積・重心・バウンディングボックスが解析値またはFreeCADによる計算値と一致しています（[参照テスト](docs/oracle.md)）。残る1個は既知のバグとして追跡されています。

- **スケッチと拘束:** 線分、円弧、スプライン、テキストなどに対応。独自の拘束ソルバーと、パラメーターで制御する寸法を使用します。
- **フィーチャー:** 押し出し、回転、スイープ、ロフト、フィレット、面取り、シェル、抜き勾配、穴、ねじ、パターン、ミラー、分割、結合を、編集可能なパラメトリックタイムラインで管理できます。
- 単位を扱える式に対応した**パラメーターとコンフィギュレーション**。
- ジョイント、モーションスタディ、接触セット、干渉、質量特性を扱える**アセンブリ**。
- フランジ、ヘム、折り曲げ・展開、展開図に対応した**板金**。2つのエッジフランジの角の接合方法を、**突き合わせ（Butt）**、**部分重ね（Partial overlap）**、**完全重ね（Full overlap）**から選べます。
- **樹脂筐体向けのフィーチャー。**
- **ファイル:** 対応範囲内でのSTEP、IGES、3MF、STL、OBJ、glTFの入出力、URDFエクスポート、`.sc`設計ファイル。旧リリースの`.solidcraft`ファイルも開けます。
- **デスクトップアプリ、ブラウザーアプリ、ヘッドレスCLI、MCPサーバー**で、同じコマンドを利用できます。

機能の全一覧は[docs/capabilities.md](docs/capabilities.md)と[docs/features.md](docs/features.md)、進捗と計画は[ROADMAP.md](ROADMAP.md)にあります。
[制作例](docs/showcase.md)、[3Dマウス対応](docs/3d-mouse.md)、[アーキテクチャー](docs/architecture.md)も参照してください。

## ソースからビルド

```sh
cargo run --release -p solidcraft -- --sample      # desktop app with a sample part
cargo run --release -p solidcraft-cli -- commands  # the command registry
cargo run --release -p solidcraft-cli -- run examples/bracket.json --out bracket.step
cargo xtask ci                                     # fmt, clippy, tests, icons, assets, layers, wasm
```

その他のコマンド、Windows向けクロスビルド、ブラウザー版のビルドは[docs/building.md](docs/building.md)を参照してください。

## AIエージェント（MCP）

`solidcraft-cli mcp`は[Model Context Protocol](https://modelcontextprotocol.io)サーバーです。
ヘッドレスでは独立した設計セッションを実行します。`--connect`を付けると起動中のアプリを操作するので、作業の様子を確認できます。
Claude Codeへの登録は`claude mcp add solidcraft -- solidcraft-cli mcp`です。
ターミナルで`solidcraft-cli`が見つからない場合（古いWindowsインストーラーは`PATH`に追加しません）、実行ファイルのフルパスを指定してください。既定は`"C:\\Program Files\\SolidCraft\\solidcraft-cli.exe"`です。
ツール、アクセス規則、セッション例は[docs/mcp.md](docs/mcp.md)にあります。

Pythonを実行するエージェントやスクリプトには、PyPIの型付きクライアントもあります。`pip install solidcraft`でインストールできます（[python/README.md](python/README.md)、[docs/python-api.md](docs/python-api.md)）。

## スクリプト

スクリプトは、UIと同じコマンドを並べたJSONリストです。`solidcraft-cli run`で実行します。
書式と例は[docs/scripts.md](docs/scripts.md)を参照してください。[ブラウザーコマンドAPI](docs/browser-api.md)からページを操作することもできます。

## プラグイン（実験的なデスクトップ用ランタイム）

プラグインは、SolidCraft本体にコンパイルして組み込まずに、別途配布する機能を追加します。
初期ランタイムでは、ユーザーが明示的に実行を求めた**WebAssemblyコンポーネント**を読み込みます。
フォルダーを配置する、設定で有効にする、設計ファイルを開く、といった操作だけではプラグインコードを実行しません。
インターフェースは実験段階です。WITパッケージは`craft:plugin@0.2.0`、ケイパビリティーは`commands@0.2`です（0.1向けのプラグインも動作します）。
0.xの間はマイナーバージョン更新で以前のバージョンとの互換性が失われる場合があります。ホストにない機能を要求するプラグインは、理由を明示して実行を拒否します。更新後はプラグインを再確認してください。
デスクトップアプリとヘッドレスCLIでは同じコマンドを使います。ブラウザーでの実行、自動ダウンロードと更新、独自パネル、プラグイン定義のパラメトリックフィーチャー型は今後の課題です。

### インストールと検査

パッケージは、IDと同じ名前のフォルダーに`plugin.json`と`.wasm`コンポーネントを格納したものです。
**Preferences > Plugins**には、ユーザーごとのデータフォルダー内のパッケージが表示されます。
Windowsでは`%LOCALAPPDATA%/SolidCraft/plugins`、macOSでは`~/Library/Application Support/SolidCraft/plugins`、Linuxでは`${XDG_DATA_HOME:-~/.local/share}/solidcraft/plugins`です。
**Show in folder**でその場所を開けます。別のフォルダー内のパッケージを検査し、明示的に実行することもできます。ホストが何かをダウンロードすることはありません。

最小構成のマニフェストは次のとおりです。プラグインパッケージとサンプルは、[プラグインRFC](docs/rfcs/0002-plugins.md)に従い、このリポジトリの外で管理します。

```json
{
  "id": "example-box",
  "name": "Example box",
  "version": "0.1.0",
  "description": "Create an ordinary editable box from dimensions.",
  "capabilities": ["commands@0.1"],
  "runtime": {
    "module": "plugin.wasm",
    "entries": ["make"],
    "commands": ["solid.box"],
    "limits": {"fuel": 10000000, "memory_mib": 64, "deadline_ms": 5000}
  }
}
```

CLIのJSONスクリプト、MCPの`execute`、デスクトップ制御チャネルの`engine.execute`から、`{"path":"/path/to/example-box"}`を渡して`plugin.inspect`を実行します。
マニフェストとコンポーネントを実行せずに読み取り、宣言されたコマンド、制限、SHA-256の`approval`ハッシュを返します。
そのハッシュを使用する前に、作者、コード、要求する権限を確認してください。検査だけではパッケージを承認しません。
既存のメタデータのみのパッケージは一覧表示できますが、ランタイムを宣言するまで実行できません。

### 明示的な実行

検査したパッケージを確認してから、次を実行します。

```json
{
  "command": "plugin.run",
  "params": {
    "path": "/path/to/example-box",
    "approval": "<exact approval hash returned by plugin.inspect>",
    "entry": "make",
    "params": {"length": 20, "width": 10, "height": 3}
  }
}
```

たとえば、このコマンドをJSON配列に入れて保存し、`solidcraft-cli run commands.json`で実行できます。
起動中のデスクトップアプリには、単独の`engine.execute`リクエストの`command`と`params`として送ります（[制御プロトコル](docs/control-protocol.md)）。
ネイティブホストはワーカー上で実行し、ウィンドウの応答を維持します。停止や設計変更があると未確定の結果を破棄します。外部コードを自動的に再実行しません。
デスクトップのバッチやスクリプトでは`plugin.run`を個別に送る必要があります。ヘッドレスCLIスクリプトでは通常のコマンドとして含められます。

ハッシュは**マニフェストとコンポーネントの両方の正確なバイト列**に対応するため、更新されたパッケージには再検査と権限の再確認が必要です。
これは内容の識別子であり、署名や作者の評価を示すものではありません。エージェントチャットは外部プラグインコードを実行する前に確認します。
MCPと制御チャネルは既存のファイルアクセス範囲を維持します。必要に応じてパッケージフォルダーを明示的に許可してください。パッケージ名を指定しても別のフォルダーへのアクセス権は付与されません。

### ユーザーが設定するリソース上限

呼び出しの既定値は**fuel 10,000,000、ゲストメモリー64 MiB、5000 ms**です。
ホスト側の既定の上限は**fuel 100,000,000,000、メモリー128 MiB**です。
パッケージはfuel、メモリー、コマンドのホスト呼び出し回数、ゲスト計算時間について、より大きい予算を宣言できます。ただし、ホストの上限を明示的に引き上げ、そのパッケージの正確な内容を承認するまでは実行を拒否します。
`plugin.inspect`は実行を伴わず、要求が大きすぎる場合でも、要求された制限、現在の`host_limits`、`within_host_limits`、`limits_error`を報告します。

ネイティブGUIでは**Preferences > Plugins**を開き、**Max plugin fuel**、**Max plugin memory (MiB)**、**Max plugin host calls**、**Max plugin guest time (ms)**を入力し、**Apply**または**OK**を選びます。Enterでも確定できます。
**Cancel**は最後のApply以降の変更を戻し、**Restore defaults**はこのページを初期値に戻します。設定はユーザー設定に保存され、設計ファイルには含まれません。

単独のCLIまたはヘッドレスMCPでは、次の内容の`plugin-limits.json`など、UTF-8のJSONファイルを作成します。

```json
{"max_fuel": 200000000000, "max_memory_mib": 512, "max_host_calls": 2000, "max_deadline_ms": 120000}
```

起動時に明示的に指定します。

```text
solidcraft-cli --plugin-limits plugin-limits.json run inspect-plugin.json --results
solidcraft-cli --plugin-limits plugin-limits.json mcp --headless --allow-path /path/to/plugins
```

省略した項目は元のホスト上限を使います。デスクトップに接続したセッションではGUIの設定を使い、CLIから上書きできません。
fuel、ホスト呼び出し回数、ゲスト実行期限のミリ秒値は、`u64::MAX`までの正の整数を丸めずに受け付けます。
現在のWasm32 ABIではゲストメモリーの上限は4096 MiBで、この技術的な境界を変えるには別のランタイムABIが必要です。
これらの設定は、パッケージが宣言する予算の変更、実行、権限追加、失敗した呼び出しの再試行を行うものではありません。
マニフェストとコンポーネントを確認し、内容に対応する承認ハッシュを取得して、明示的に呼び出してください。マニフェストの予算が変わった場合も新しい承認ハッシュが必要です。
上限はマシンの利用可能なリソース内に設定してください。ゲスト実行の制限であり、SolidCraft全体のメモリーやネイティブCAD処理全体の制限ではありません。
ゲスト計算の期限はネイティブホスト処理中に一時停止します。コマンドの制限時間の既定値は30秒、コマンドのホスト呼び出し回数の上限は256です。これを超える承認済み要求には、これらの上限の引き上げも必要です。
既存の要求の既定値は引き続き256回とゲスト計算5秒です。

単独のCLIとヘッドレスMCPは、デスクトップアプリ用にインストールされたプラグインを使います。そのセッションで与えた承認は、その実行中に有効です。
`--keep-plugin-approvals`を追加すると、デスクトップアプリと共有して実行間でも承認を保持でき、インストールと承認を一度で済ませられます。
`--plugins-dir DIR`を使うと、CIなどでプラグインと承認を別の場所に分けられます。
保存した承認の一覧は`solidcraft-cli --keep-plugin-approvals exec plugin.grants`、取り消しは`solidcraft-cli --keep-plugin-approvals exec plugin.revoke '{"id":"PLUGIN_ID"}'`で行います（[ヘッドレスでの利用](docs/plugins.md#headless-use)）。

### 権限、実行結果、保存した設計

プラグインは、マニフェストに正確なIDを記載したMCPカタログ内のコマンドを呼び出せます。
開いている設計の外に及ぶコマンドは、`file`（保存、エクスポート、インポート、ファイルからの挿入、ライブラリー）、`doc`（設計のオープン・切り替え）、`app`（設定、ウィンドウ、診断）、`plugin`（プラグインの検査・実行）に分類されます。
マニフェストの`runtime.permissions.command_groups`で要求し、ユーザーが許可しない限り、各グループの呼び出しは拒否されます。このバージョンにはまだ許可用UIがありません。
ファイルシステム呼び出しには、対応するマニフェスト権限と、承認済みフォルダーへのアクセス許可が必要です。
`file`と`doc`のネイティブコマンドも呼び出し元のファイルアクセス範囲に従い、プラグインへの許可で範囲を広げることはできません。
フォルダーを明示的に承認した場合も、隠し項目はプラグインのアクセス範囲から除外されます。
時計の利用にはマニフェストでの権限指定が必要で、指定がなければ固定のエポックを返します。WASI、ソケット、プロセスのAPIはリンクされていません。

設計コンテナーは、プラグイン固有データ用に`plugins/<plugin-id>/`を予約します。
有効で読み取り可能なファイルは、プラグインがない場合も変更せずに保持し、保存し直します。上限は全プラグイン合計で設計ごとに1024ファイルです（[設計内のプラグインデータの規則](docs/plugins.md#plugin-data-in-a-design)）。
未対応の名前は無視します。超過ファイルや、対応形式でも読み取れないデータがある場合は、名前を含む警告を表示して設計を開きます。
自動保存や別ファイルへの名前を付けて保存でも、編集内容、読み取り可能なデータ、省略に関する警告を保持します。
読み取れなかった元データを置き換える書き込みのみ拒否します。復旧や部分コピーでも、この元データの保護を維持します。
プラグインは`storage@0.1`ケイパビリティーで自身の設計データにアクセスします。
検査コマンドからモデル情報が開示されることもあるため、権限として確認してください。
特に、任意の`model.mesh`権限は、要求されたボディーの評価済み頂点と三角形を、所属コンポーネントの座標系（ミリメートル）で、明示的な転送上限付きで公開します。変換は行いません。

編集は設計の独立したコピーに対して実行します。成功した呼び出しだけを、**1回のUndo操作**として採用します。
トラップ、fuelの枯渇、メモリー上限、無効な結果、ホスト呼び出しの拒否が起きると、トランザクションを破棄し、元の設計とUndo・Redo履歴を保持します。
ホストは、生成されたネイティブフィーチャーを検証してから受け入れます。拒否されたホスト呼び出しをプラグインが捕捉しても、それ以前の部分的な編集を確定することはできません。
ゲストの高負荷ループはfuelと実行期限で制限します。ガイドでは、コンポーネントのコンパイルと、許可されたネイティブコマンドの実行のコストを分けて説明しています。

結果は通常のネイティブフィーチャーです。プラグインがなくても保存、Undo、Redo、再構築ができます。
パッケージを削除すると以後の呼び出しができなくなりますが、作成済みのフィーチャーは消えません。
この初期バージョンでは、プラグインのパラメーターを変えるには再度呼び出します。プラグイン固有のタイムライン評価フックはまだありません。
**Preferences > Plugins**でプラグインを無効にすると、以後のデスクトップからの呼び出しを拒否します。実行中に無効化したりリソース上限を変更したりすると、結果を採用しません。
CLIプロセスには独自のセッションポリシーがあり、デスクトップアプリの設定を読み取りません。

完全なマニフェスト、対応するコマンドの範囲、制限、ビルドオプション、テスト、現在の制約は[ランタイム・作者向けガイド](docs/plugin-runtime.md)を参照してください。
パッケージの段階的な検証と期待結果は[英語のテストガイド](docs/plugin-test-guide.md)にあります。
既存の[パラメトリックプラグイン設計](docs/plugins.md)は、別の将来段階として扱います。

## 貢献

協力を歓迎します。[CONTRIBUTING.md](CONTRIBUTING.md)には、ビルドとテスト、コード構成、クリーンルーム方式とライセンスの規則、特に協力が求められている分野が記載されています。
本家の公開タスクは[GitHub Issues](https://github.com/tangency-labs/solidcraft/issues)、交流の場は[Discord](https://discord.gg/FtU4NQNVDH)にあります。

## スポンサー

[![BlacksmithによるCI支援](docs/sponsors/blacksmith-ci-powered.png)](https://www.blacksmith.sh)

SolidCraftの継続的インテグレーションは[Blacksmith](https://www.blacksmith.sh)上で実行され、CI実行時間の支援を受けています。

## 免責事項

このリポジトリのファイルは現状のまま提供され、保証、責任の負担、補償はありません。
Tangency Labsおよび貢献者は、有害または違法な利用について責任を負いません。[DISCLAIMER.md](DISCLAIMER.md)をお読みください。

<a id="licence"></a>

## ライセンス

MIT OR Apache-2.0から選択できます。[クリーンルーム方式の貢献規則](AGENTS.md)に従って開発されています。
第三者のコードとアセットは、それぞれに記載されたライセンスと帰属表示を維持します。

これには、UIキット、テーマのデザイントークン、lookのグリフ、テーマ、アイコンのコードなど、ユーザーインターフェースのコードも含まれます。
SolidCraftのブランドとアートワークには、別途[LICENSE-BRAND](LICENSE-BRAND)が適用されます。
対象はSolidCraftの名称、ロゴ、アプリアイコン、ブランドキット、およびインターフェースのアイコン画像（`crates/look/icons/design/svg`内のSVG原本）です。
SolidCraftの一部としては自由に使用できます。別のプログラムや製品で使用する場合は、事前にメンテナーの書面による許可が必要です。
各アセットファイルのライセンスは[ATTRIBUTION.md](ATTRIBUTION.md)に記載されています。

SolidCraftは独立したプロジェクトです。公開ドキュメント、一般的なCADの慣習、ユーザーの意見に基づいて動作を設計しています。
参照テストでは解析値とオープンソースのツールを使用しています。
SolidCraftはAutodesk、Dassault Systèmes、PTC、Siemens、その他のCADベンダーと提携しておらず、これらの企業からの後援や推奨も受けていません。
Fusion、AutoCAD、Inventor、SolidWorks、CATIA、Onshape、Creo、Blender、Tinkercadは各所有者の商標であり、互換性を説明する目的でのみ記載しています（[NOTICE](NOTICE)）。

[badge-windows]: https://img.shields.io/badge/Windows-Download-0078D6?style=for-the-badge&logo=data%3Aimage%2Fsvg%2Bxml%3Bbase64%2CPHN2ZyB4bWxucz0iaHR0cDovL3d3dy53My5vcmcvMjAwMC9zdmciIHZpZXdCb3g9IjAgMCAyNCAyNCIgZmlsbD0id2hpdGUiPjxwYXRoIGQ9Ik0yIDJoOS41djkuNUgyek0xMi41IDJIMjJ2OS41aC05LjV6TTIgMTIuNWg5LjVWMjJIMnpNMTIuNSAxMi41SDIyVjIyaC05LjV6Ii8%2BPC9zdmc%2B
[badge-macos]: https://img.shields.io/badge/macOS-Apple_silicon-333333?style=for-the-badge&logo=apple&logoColor=white
[badge-macos-intel]: https://img.shields.io/badge/macOS-Intel-333333?style=for-the-badge&logo=apple&logoColor=white
[badge-linux]: https://img.shields.io/badge/Linux-AppImage-E95420?style=for-the-badge&logo=linux&logoColor=white
[badge-snap]: https://img.shields.io/badge/Snap-Download-82BEA0?style=for-the-badge&logo=snapcraft&logoColor=white
[badge-web]: https://img.shields.io/badge/Web-Try_in_browser-2EA44F?style=for-the-badge&logo=data%3Aimage%2Fsvg%2Bxml%3Bbase64%2CPHN2ZyB4bWxucz0iaHR0cDovL3d3dy53My5vcmcvMjAwMC9zdmciIHZpZXdCb3g9IjAgMCAyNCAyNCIgZmlsbD0ibm9uZSIgc3Ryb2tlPSJ3aGl0ZSIgc3Ryb2tlLXdpZHRoPSIyIj48Y2lyY2xlIGN4PSIxMiIgY3k9IjEyIiByPSIxMCIvPjxwYXRoIGQ9Ik0yIDEyaDIwTTEyIDJhMTUgMTUgMCAwIDEgMCAyME0xMiAyYTE1IDE1IDAgMCAwIDAgMjAiLz48L3N2Zz4%3D
[windows-msi]: https://github.com/tangency-labs/solidcraft/releases/latest/download/solidcraft-windows-x64.msi
[macos-dmg]: https://github.com/tangency-labs/solidcraft/releases/latest/download/solidcraft-macos-aarch64.dmg
[macos-intel-dmg]: https://github.com/tangency-labs/solidcraft/releases/latest/download/solidcraft-macos-x86_64.dmg
[linux-appimage]: https://github.com/tangency-labs/solidcraft/releases/latest/download/solidcraft-linux-x86_64.AppImage
[linux-snap]: https://github.com/tangency-labs/solidcraft/releases/latest/download/solidcraft-linux-x86_64.snap
[snap-install]: https://docs.solidcraft.io/guide/getting-started.html#linux-snap
[web-app]: https://solidcraft.io/app
