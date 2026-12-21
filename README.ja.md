# loco_rqrcode

[![crates.io](https://img.shields.io/crates/v/loco_rqrcode.svg)](https://crates.io/crates/loco_rqrcode)
[![docs.rs](https://img.shields.io/docsrs/loco_rqrcode)](https://docs.rs/loco_rqrcode)
[![CI](https://github.com/tms-vunguyen1/loco_rqrcode/actions/workflows/ci.yml/badge.svg)](https://github.com/tms-vunguyen1/loco_rqrcode/actions/workflows/ci.yml)
[![MSRV](https://img.shields.io/crates/msrv/loco_rqrcode)](https://crates.io/crates/loco_rqrcode)
[![Downloads](https://img.shields.io/crates/d/loco_rqrcode)](https://crates.io/crates/loco_rqrcode)
[![License: MIT](https://img.shields.io/crates/l/loco_rqrcode)](https://github.com/tms-vunguyen1/loco_rqrcode/blob/main/LICENSE)

[English](https://github.com/tms-vunguyen1/loco_rqrcode/blob/main/README.md) · **日本語** · [Tiếng Việt](https://github.com/tms-vunguyen1/loco_rqrcode/blob/main/README.vi.md)

**loco_rqrcode** は、QR コードを生成してさまざまな形式に描画するライブラリです。Ruby gem [rqrcode](https://github.com/whomwah/rqrcode)（rqrcode 3.2.0 / rqrcode_core 2.1.0）の非公式 Rust 移植版で、原作者とは関係ありません。

rqrcode を知っていれば、この crate もすぐに使えます。メソッド名、オプション名、デフォルト値が同じで、**出力もバイト単位で同一**です（PNG は画像がピクセル単位で同一）。これは本物の gem から生成したフィクスチャで検証しています。[Loco](https://loco.rs) ユーザー向けに作りましたが、どの Rust プロジェクトでも使えます。

https://github.com/user-attachments/assets/beb228dd-481c-4c4f-b192-9cd9ba20d039

▶ [1 分のデモ動画を見る](https://github.com/tms-vunguyen1/loco_rqrcode/releases/download/v0.1.0/loco_rqrcode-demo.mp4)：ブラウザでの各レンダラー、ターミナルに出力した QR コード、Ruby gem と Rust で同じ SHA-256、そしてベンチマーク。

## インストール

アプリケーションの `Cargo.toml` に追加します：

```toml
[dependencies]
loco_rqrcode = "0.2"
```

または次を実行します：

```sh
cargo add loco_rqrcode
```

## 基本的な使い方

```rust
use loco_rqrcode::{QRCode, kw};

fn main() -> Result<(), loco_rqrcode::Error> {
    let qr = QRCode::new("https://kyan.com", kw! {})?;

    println!("{}", qr.to_s(kw! {}));
    // to_s(kw!{dark: "x", light: " "}) // defaults
    Ok(())
}
```

```text
xxxxxxx xxxxxxx  xxx  xxxxxxx
x     x  x  xxx   xx  x     x
x xxx x xx x x     xx x xxx x
x xxx x      xx xx xx x xxx x
x xxx x x x       xxx x xxx x
x     x  xxx x xx x x x     x
...
```

これは Ruby の `puts qr.to_s` と 1 文字ずつ同じ出力です。手軽ですが読み取りには向かないので、下の[レンダラー](#レンダラー)のどれかを使ってください。

`kw!{...}` はキーワード引数の書き方です。変更したいオプションだけを書けば、残りは rqrcode のデフォルト値になります。オプション名を打ち間違えるとコンパイルエラーになります。`kw!{}` は「オプションなし」です。

### 詳細オプション

内部の `rqrcode_core` 移植部分が提供する QR コード生成オプションです。データ構造だけが必要なら `qr.qrcode()`（または `loco_rqrcode::rqrcode_core::QRCode`）を使ってください。

```text
QRCode::new(data, kw!{...}) -> Result<QRCode, Error>

  data - エンコードするデータ：&str / String / &[u8] / Vec<u8>、またはセグメント
         （Segment { data, mode } の配列、スライス、Vec）

  size - QR コードのサイズ（usize）、1..=40
         （デフォルトはデータが収まる最小サイズ）

  max_size - 自動で選ぶ最大サイズ（usize）
         （デフォルト 40）

  level - 誤り訂正レベル：
    * Level::L  7% まで復元可能
    * Level::M 15% まで復元可能
    * Level::Q 25% まで復元可能
    * Level::H 30% まで復元可能（デフォルト Level::H）

  mode - QR コードのモード（デフォルトは入力データに応じて Number、Alphanumeric、
         Byte8bit のいずれか。data がセグメントでない場合のみ使われる）：
    * Mode::Number
    * Mode::Alphanumeric
    * Mode::Byte8bit
```

例

```rust
use loco_rqrcode::{Level, Mode, QRCode, Segment, kw};

fn main() -> Result<(), loco_rqrcode::Error> {
    let simple_qrcode = QRCode::new(
        "https://kyan.com",
        kw! {size: 2, level: Level::M, mode: Mode::Byte8bit},
    )?;

    let segment_qrcode = QRCode::new([Segment { data: "foo", mode: Mode::Byte8bit }], kw! {})?;

    let multi_qrcode = QRCode::new(
        [
            Segment { data: "foo", mode: Mode::Byte8bit },
            Segment { data: "BAR1", mode: Mode::Alphanumeric },
        ],
        kw! {},
    )?;

    // The data structure: modules, version, mode, error correction level
    let core = multi_qrcode.qrcode();
    println!("version {} with {} modules per side", core.version(), core.module_count());
    println!("dark at (0, 0)? {}", core.checked(0, 0)?);
    let _ = (simple_qrcode, segment_qrcode, core.modules());
    Ok(())
}
```

## レンダラー

QR コードは特定の形式で出力したいことが多いはずです。各レンダラーには rqrcode と同じ名前、同じデフォルト値のオプションがあります。

### `as_svg`

単体で完結した SVG を `String` として出力します。

```text
オプション：

offset          - QR コードの周囲の余白（ピクセル）
                  （デフォルト 0）
offset_x        - X 方向の余白（ピクセル）
                  （デフォルト offset）
offset_y        - Y 方向の余白（ピクセル）
                  （デフォルト offset）
fill            - 背景色。例："ffffff"、sym("white")、sym("currentColor")
                  （デフォルトなし）
color           - 前景色。例："000"、sym("black")、sym("currentColor")
                  （デフォルト "000"）
module_size     - 1 モジュールのピクセルサイズ
                  （デフォルト 11）
shape_rendering - SVG 属性：auto | optimizeSpeed | crispEdges | geometricPrecision
                  （デフォルト crispEdges）
standalone      - 完全な SVG ファイルにするか、他の SVG に埋め込む svg だけにするか
                  （デフォルト true）
use_path        - <rect> の代わりに <path> で描画し、サイズを大きく削減する
                  （デフォルト false）
viewbox         - svg.width と svg.height の代わりに svg.viewBox を使い、CSS で
                  拡大縮小できるようにする
                  （デフォルト false）
svg_attributes  - 追加する <svg> 属性。順序付きの (キー, 値) ペア。既存の属性は残る
                  （デフォルトなし）
```

文字列の色は 16 進カラーとして扱われ `#` が付きます。`sym("name")`（Ruby の `:name`）はそのまま使われます。

例

```rust
use loco_rqrcode::{QRCode, kw};

fn main() -> Result<(), loco_rqrcode::Error> {
    let qrcode = QRCode::new("http://github.com/", kw! {})?;

    // NOTE: showing with default options specified explicitly
    let svg = qrcode.as_svg(kw! {
        color: "000",
        shape_rendering: "crispEdges",
        module_size: 11,
        standalone: true,
        use_path: true,
    });
    std::fs::write(std::env::temp_dir().join("github-qrcode.svg"), svg).unwrap();
    Ok(())
}
```

![github の URL の QR コード](https://raw.githubusercontent.com/tms-vunguyen1/loco_rqrcode/main/assets/github-qrcode.svg)

### `as_html`

モジュールごとに `<td class="black">` または `<td class="white">` を持つ `<table>` を出力します。2 つのクラスのスタイルは自分の CSS で指定してください。オプションはありません。

例

```rust
use loco_rqrcode::{QRCode, kw};

fn main() -> Result<(), loco_rqrcode::Error> {
    let qrcode = QRCode::new("http://github.com/", kw! {})?;
    let html = qrcode.as_html();
    assert!(html.starts_with(r#"<table><tr><td class="black"></td>"#));
    Ok(())
}
```

### `as_ansi`

ターミナルに表示するための、ANSI カラーコード付きの文字列を出力します。

```text
オプション：

light           - 明るいモジュールの ANSI コード
                  （デフォルト "\x1b[47m"）
dark            - 暗いモジュールの ANSI コード
                  （デフォルト "\x1b[40m"）
fill_character  - 書き出す文字
                  （デフォルト "  "）
quiet_zone_size - 周囲の余白
                  （デフォルト 4）
```

例

```rust
use loco_rqrcode::{QRCode, kw};

fn main() -> Result<(), loco_rqrcode::Error> {
    let qrcode = QRCode::new("http://github.com/", kw! {})?;

    // NOTE: showing with default options specified explicitly
    let ansi = qrcode.as_ansi(kw! {
        light: "\x1b[47m",
        dark: "\x1b[40m",
        fill_character: "  ",
        quiet_zone_size: 4,
    });
    print!("{ansi}");
    Ok(())
}
```

### `to_s`

[基本的な使い方](#基本的な使い方)のように、モジュールごとに 1 文字のプレーンテキストです。

```text
オプション：

dark            - 暗いモジュールの文字列
                  （デフォルト "x"）
light           - 明るいモジュールの文字列
                  （デフォルト " "）
quiet_zone_size - 周囲の余白（モジュール数）
                  （デフォルト 0）
```

### `as_png`

`Png` を返します。rqrcode が返す `ChunkyPNG::Image` の移植で、メモリ上の画像です。ピクセルを読む（`width()`、`height()`、`pixels()`、`get_pixel(x, y)`）、`to_s()` / `to_blob()` でエンコードする、`save(path)` で保存する、のいずれもできます。デフォルトで有効な `png` フィーチャーが必要です。

```text
オプション：

fill  - 背景色（デフォルト "white"）
color - 前景色（デフォルト "black"）
file  - このパスにも保存する。rqrcode と同じく 1 ビットのグレースケール
compression - `file` で使う Zlib の圧縮レベル 0..=9
              （デフォルト 6）

サイズの決め方は 2 種類あります。

* オリジナル：ぼやけて読み取りにくい画像になることがある
* Google Chart API 風：指定した画像サイズに収まるようにモジュールサイズを決める

オプションなし、または size を指定したときは Google 風が使われます。

*Google 風*

size            - PNG 全体のサイズ（ピクセル）。収まるようにモジュールサイズを計算する
                  （デフォルト 120）
border_modules  - モジュールの周りの白い余白の幅（モジュール数）
                  （デフォルト 4）

-- QR コードのクワイエットゾーンを理解していない限り border_modules は変更しないこと --

*オリジナル*

module_px_size    - 1 モジュールのピクセル数
                    （デフォルト 6）
border_modules    - 余白の幅（モジュール数）
                    （デフォルト 4）
resize_gte_to     - 画像がこのピクセル数以上になるよう module_px_size を決める
resize_exactly_to - 完成した画像をちょうどこのピクセル数にリサイズする
                    （ChunkyPNG と同じ最近傍法）
```

例

```rust
use loco_rqrcode::{QRCode, kw};

fn main() -> Result<(), loco_rqrcode::Error> {
    let qrcode = QRCode::new("http://github.com/", kw! {})?;

    // NOTE: showing with default options specified explicitly
    let png = qrcode.as_png(kw! {
        border_modules: 4,
        color: "black",
        fill: "white",
        module_px_size: 6,
        size: 120,
    })?;

    assert_eq!((png.width(), png.height()), (120, 120));
    std::fs::write(std::env::temp_dir().join("github-qrcode.png"), png.to_s()).unwrap();
    Ok(())
}
```

![github の URL の QR コード](https://raw.githubusercontent.com/tms-vunguyen1/loco_rqrcode/main/assets/github-qrcode.png)

色は ChunkyPNG のルールに従い、次のように書きます：

```rust
use loco_rqrcode::{QRCode, kw};

fn main() -> Result<(), loco_rqrcode::Error> {
    let qr = QRCode::new("http://github.com/", kw! {})?;
    qr.as_png(kw! {color: "red"})?;                // "red", "Light Blue @ 0.5"
    qr.as_png(kw! {color: "#fc0000"})?;            // "#fc0000", "fc0", "#fc000080"
    qr.as_png(kw! {color: 0xfc0000ffu32})?;        // 0xfc0000ff
    qr.as_png(kw! {color: ("red", 128)})?;         // ["red", 128]
    qr.as_png(kw! {color: (252, 0, 0)})?;          // [252, 0, 0]
    qr.as_png(kw! {fill: (255, 255, 255, 0)})?;    // [255, 255, 255, 0]
    Ok(())
}
```

ChunkyPNG と同じく、数字だけの文字列は 10 進の整数です。`"000"` は `#000` ではなく `0`（透明な黒）になります。黒にするには `"#000"` と書いてください。

`to_s()` と `save()` は可逆の PNG を書き出します。画像が白黒だけなら 1 ビットのグレースケール、そうでなければ 8 ビットの RGBA です。ChunkyPNG は別のエンコード（インデックスカラーなど）を選ぶことがありますが、ピクセルは同じです。`file` は rqrcode と同じく色に関係なく 1 ビットのグレースケールで書くため、明るい色は白になることがあります。色を残すには `png.save(path)` を使ってください。

## エラー

rqrcode が例外を投げる場面では、loco_rqrcode は同じメッセージの `Err` を返します。`Error` は `#[non_exhaustive]` なので、`match` には `_` のアームが必要です。

```rust
use loco_rqrcode::{Error, Mode, QRCode, kw};

fn main() {
    match QRCode::new("abc", kw! {mode: Mode::Number}) {
        Err(Error::Argument(message)) => assert_eq!(message, "Not a numeric string `abc`"),
        Err(other) => panic!("unexpected: {other}"),
        Ok(_) => panic!("expected an error"),
    }

    let too_long = "x".repeat(40);
    let err = QRCode::new(too_long.as_str(), kw! {size: 1}).err().unwrap();
    assert_eq!(err.to_string(), "code length overflow. (332>72). (Try a larger size!)");
}
```

| Ruby | Rust |
|---|---|
| `RQRCodeCore::QRCodeArgumentError` | `Error::Argument(message)` |
| `RQRCodeCore::QRCodeRunTimeError` | `Error::RunTime(message)` |
| `as_png` の `ArgumentError`（未知の色）、`ZeroDivisionError`（`resize_exactly_to: 0`） | `Error::Png(message)` |

## Ruby → Rust

| Ruby | Rust |
|---|---|
| `qr = RQRCode::QRCode.new("hello")` | `let qr = QRCode::new("hello", kw!{})?;` |
| `RQRCode::QRCode.new("hello", level: :m, size: 4)` | `QRCode::new("hello", kw!{level: Level::M, size: 4})?` |
| `RQRCode::QRCode.new("123", mode: :number)` | `QRCode::new("123", kw!{mode: Mode::Number})?` |
| `RQRCode::QRCode.new([{data: "foo", mode: :byte_8bit}, {data: "BAR1", mode: :alphanumeric}])` | `QRCode::new([Segment { data: "foo", mode: Mode::Byte8bit }, Segment { data: "BAR1", mode: Mode::Alphanumeric }], kw!{})?` |
| `qr.to_s(dark: "#", light: ".")` | `qr.to_s(kw!{dark: "#", light: "."})` |
| `qr.as_ansi(quiet_zone_size: 2)` | `qr.as_ansi(kw!{quiet_zone_size: 2})` |
| `qr.as_html` | `qr.as_html()` |
| `qr.as_svg(module_size: 4, color: "f00")` | `qr.as_svg(kw!{module_size: 4, color: "f00"})` |
| `qr.as_svg(color: :red)` | `qr.as_svg(kw!{color: sym("red")})` |
| `qr.as_svg(svg_attributes: {id: "qr"})` | `qr.as_svg(kw!{svg_attributes: [("id", "qr")]})` |
| `qr.qrcode.checked?(row, col)` | `qr.qrcode().checked(row, col)?` |
| `qr.qrcode.modules`, `.version`, `.mode` | `qr.qrcode().modules()`, `.version()`, `.mode()` |
| `rescue RQRCodeCore::QRCodeArgumentError => e` | `Err(Error::Argument(message))` |
| `rescue RQRCodeCore::QRCodeRunTimeError => e` | `Err(Error::RunTime(message))` |

## Loco で使う

```rust,ignore
use loco_rqrcode::{QRCode, kw};
use loco_rs::prelude::*;

pub async fn qr() -> Result<Response> {
    let qr = QRCode::new("https://loco.rs", kw! {}).map_err(Error::wrap)?;
    let svg = qr.as_svg(kw! {use_path: true, viewbox: true});
    Ok(([("content-type", "image/svg+xml")], svg).into_response())
}

pub fn routes() -> Routes {
    Routes::new().add("/qr", get(qr))
}
```

（この crate は Loco に依存しないため、この例は `cargo test` では実行されません。loco-rs 1.4.0 でコンパイルできることを確認済みです。）

## 互換性

以下のケースはすべて本物の gem（Ruby 3.2.1、rqrcode 3.2.0、rqrcode_core 2.1.0）を実行して生成したもので、Rust の出力はバイト単位で一致しなければなりません（PNG ファイルはデコード後のピクセルが一致）。生成スクリプトはタグ [`ruby-fixtures-3.2.0-png`](https://github.com/tms-vunguyen1/loco_rqrcode/tree/ruby-fixtures-3.2.0-png/fixtures/ruby) に残してあります。

| 機能 | ケース数 | 一致率 |
|---|---|---|
| `new`, `modules`, `version`, `mode`, errors | 2,335（rqrcode_core 自身のテストの入力 185 件を含む） | 100% |
| `checked` | 6 | 100% |
| `to_s` | 72 | 100% |
| `as_ansi` | 71 | 100% |
| `as_html` | 8 | 100% |
| `as_svg` (rect and path) | 228 | 100% |
| `as_png` (image, `to_s`, `file`) | 187 | 100% |

`as_png` では、画像そのもの（サイズとすべてのピクセル）を完全に比較し、書き出した PNG（`to_s` と `file`）をデコードしたピクセルが gem のものと一致することも確認しています。

40 バージョン × 4 レベルの組み合わせ、または 8 つのマスクパターンのどれかがフィクスチャに欠けていても、テストは失敗します。

gem 自身のテストスイートの呼び出しはすべて再現しています。例外は Rust では書けない rqrcode_core の 30 件で、未知のレベル（`level: :a` など）が 23 件、文字列でもセグメント配列でもないデータが 7 件です（[Ruby との違い](#ruby-との違い)を参照）。rqrcode の spec からは `as_png` の呼び出しを 1 件だけ除外しました。`file` に 8 ビットのトゥルーカラー、インターレースでの出力を求めるもので、簡略化した PNG エンコーダーでは対応していません。

## ベンチマーク

両側で同じケース、同じ計測方法を使っています（約 100 ms のバッチを 15 回実行した中央値、2 回の実行の平均）。Intel Core i5-8257U (1.4 GHz)、macOS、YJIT なしの Ruby 3.2.1、Rust 1.98 のリリースビルド。レンダラーは 45 バイトの URL（バージョン 6、レベル H）を描画します。

| ケース | Ruby (rqrcode) | Rust (loco_rqrcode) | 高速化 |
|---|---|---|---|
| `new("hello")` | 5.04 ms | 161 µs | 31× |
| `new(URL)`, 45 bytes | 20.8 ms | 708 µs | 29× |
| `new`, 1000 bytes, level L | 149 ms | 4.32 ms | 34× |
| `to_s` | 267 µs | 25.3 µs | 11× |
| `as_ansi` | 698 µs | 46.7 µs | 15× |
| `as_html` | 531 µs | 4.65 µs | 114× |
| `as_svg` (rect) | 1.13 ms | 260 µs | 4.3× |
| `as_svg` (path) | 1.68 ms | 325 µs | 5.2× |

出力を完全に一致させるため、Ruby のコードを 1 行ずつ移植しており、速度向上のための最適化はしていません。再現するには：

```sh
cargo bench --bench compare
cd benches/ruby && bundle install && bundle exec ruby bench.rb
```

## Ruby との違い

以下の Ruby の挙動は、すべて gem を実行して確認しました。

| Ruby | Rust | 理由 |
|---|---|---|
| `level: :m`、`level: "m"` も可 | `level: Level::M` | Rust にはシンボルがない |
| `color: :red` | `color: sym("red")` | Rust にはシンボルがない |
| `svg_attributes: {id: "qr"}` | `svg_attributes: [("id", "qr")]` | ハッシュの代わりに順序付きのペア |
| `qr.qrcode.mode` は `:mode_number`、`:mode_alpha_numk`、`:mode_8bit_byte` を返す | `qr.qrcode().mode()` は `Mode::Number`、`Mode::Alphanumeric`、`Mode::Byte8bit` を返す | `mode` オプションと同じ enum |
| `size: 0`、または `size: 41, max_size: 41`：`NoMethodError` | `Error::Argument("Given size must be between 1 and 40")`（gem にないメッセージ） | クラッシュせずエラーを返す |
| `to_s(light: "", quiet_zone_size: 1)`：`ZeroDivisionError` | クワイエットゾーンの行は空文字列になる | Rust は panic しない |
| `checked?(-1, 0)`：`QRCodeRunTimeError` | インデックスは `usize` なので負の値は渡せない | 型システム |
| 未知のレベル（`level: :z`）や String/Array 以外のデータ：`QRCodeArgumentError`、シンボル以外の mode（`mode: 5`）：`NoMethodError` | 書けない | enum と型 |
| 未知の mode のシンボルや文字列（`mode: :foo`）は黙って自動判定になる | 自動判定したい場合は `mode` を省略する | `Mode` は enum |
| セグメントのデータは任意のバイト列、`{data: "123", mode: nil}` は自動判定 | `Segment { data: &str, mode: Mode }` | 型付き構造体 |
| number/alphanumeric モードで非 UTF-8 データを渡したときのエラーメッセージは生のバイトを含む | 不正なバイトは U+FFFD で表示 | Rust の文字列は UTF-8 |
| `as_svg` の `offset`/`offset_x`/`offset_y` は `.to_i` を通る（文字列や小数は切り捨て）、`module_size: 1.5` は `width="31.5"` になり、`module_size: "5"` は `TypeError` | 整数のみ | 型付きオプション |
| `inspect`、非推奨の `dark?` | 移植していない | `inspect` はオブジェクトのアドレスを出力する |
| `as_png` の色 `[r, g, b]`、`[r, g, b, a]`、`["red", 128]` | `(r, g, b)`、`(r, g, b, a)`、`("red", 128)` | 配列の代わりにタプル |
| `file` 用の `as_png(color_mode:, bit_depth:, interlace:)` | 使えない。`file` は常に 1 ビットのグレースケール（gem のデフォルト） | PNG エンコーダーを簡略化したため。色を残すには `png.save(path)` |
| `png.to_s` は最小のエンコード（グレースケール、インデックス、RGB など）を選ぶ | 白黒なら 1 ビットのグレースケール、それ以外は 8 ビットの RGBA | ピクセルは同じ、ファイルは大きくなることがある |
| 255 を超える色成分や 32 ビットを超える数字の文字列は、32 ビットに収まらないピクセルになる | `Error::Png` | ピクセルは `u32` |
| ピクセル数がオーバーフローする、または確保できない `as_png` のサイズ（例：`size: 2**40`）でも画像を作ろうとする | `Error::Png("PNG size is too large")`（gem にないメッセージ） | Rust は panic しない |

## API ドキュメント

[https://docs.rs/loco_rqrcode](https://docs.rs/loco_rqrcode)

## ライセンス

MIT。rqrcode と rqrcode_core から移植したコードを含みます（Copyright (c) 2008 Duncan Robertson, MIT License）。[LICENSE](https://github.com/tms-vunguyen1/loco_rqrcode/blob/main/LICENSE) を参照してください。

QR コードは株式会社デンソーウェーブの登録商標です。
