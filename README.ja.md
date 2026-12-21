# loco_rqrcode

[![crates.io](https://img.shields.io/crates/v/loco_rqrcode.svg)](https://crates.io/crates/loco_rqrcode)
[![docs.rs](https://img.shields.io/docsrs/loco_rqrcode)](https://docs.rs/loco_rqrcode)
[![CI](https://github.com/tms-vunguyen1/loco_rqrcode/actions/workflows/ci.yml/badge.svg)](https://github.com/tms-vunguyen1/loco_rqrcode/actions/workflows/ci.yml)
[![MSRV](https://img.shields.io/crates/msrv/loco_rqrcode)](https://crates.io/crates/loco_rqrcode)
[![Downloads](https://img.shields.io/crates/d/loco_rqrcode)](https://crates.io/crates/loco_rqrcode)
[![License: MIT](https://img.shields.io/crates/l/loco_rqrcode)](https://github.com/tms-vunguyen1/loco_rqrcode/blob/main/LICENSE)

[English](https://github.com/tms-vunguyen1/loco_rqrcode/blob/main/README.md) · **日本語** · [Tiếng Việt](https://github.com/tms-vunguyen1/loco_rqrcode/blob/main/README.vi.md)

**loco_rqrcode** は、QR コードを生成し、SVG、PNG、HTML、ANSI ターミナル出力、プレーンテキストとして描画する Rust ライブラリです。API は小さく、オプションで指定します。`QRCode::new` でコードを作り、必要なレンダラーを呼び、変更したいオプションだけを渡します。

[Loco](https://loco.rs) のアプリを想定して作りましたが、どの Rust プロジェクトでも使えます。コアは依存関係なしで、PNG 対応を有効にすると `miniz_oxide` が加わります。Ruby gem [rqrcode](https://github.com/whomwah/rqrcode) に着想を得ています。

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

PNG 対応とその依存関係を外すには：

```toml
[dependencies]
loco_rqrcode = { version = "0.2", default-features = false }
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

手軽ですが、スキャナーでは読み取りにくいので、下の[レンダラー](#レンダラー)のどれかを使ってください。

`kw!{...}` はオプションの書き方です。変更したいオプションだけを書けば、残りはデフォルト値になります。オプション名を打ち間違えるとコンパイルエラーになります。`kw!{}` は「オプションなし」です。

### 詳細オプション

QR コード生成のオプションです。データ構造だけが必要なら `qr.qrcode()`（または `loco_rqrcode::rqrcode_core::QRCode`）を使ってください。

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

各レンダラーには独自のオプションがあります。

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

文字列の色は 16 進カラーとして扱われ `#` が付きます。`sym("name")` は色名（または `currentColor`）としてそのまま使われます。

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

### `as_png`

`Png` を返します。メモリ上の画像で、ピクセルを読む（`width()`、`height()`、`pixels()`、`get_pixel(x, y)`）、`to_s()` / `to_blob()` でエンコードする、`save(path)` で保存する、のいずれもできます。デフォルトで有効な `png` フィーチャーが必要です。

```text
オプション：

fill  - 背景色（デフォルト "white"）
color - 前景色（デフォルト "black"）
file  - このパスにも 1 ビットのグレースケールで保存する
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
                    （最近傍法）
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

色は次のように書けます：

```rust
use loco_rqrcode::{QRCode, kw};

fn main() -> Result<(), loco_rqrcode::Error> {
    let qr = QRCode::new("http://github.com/", kw! {})?;
    qr.as_png(kw! {color: "red"})?;                // a name: "red", "Light Blue @ 0.5"
    qr.as_png(kw! {color: "#fc0000"})?;            // hex: "#fc0000", "fc0", "#fc000080"
    qr.as_png(kw! {color: 0xfc0000ffu32})?;        // 0xRRGGBBAA
    qr.as_png(kw! {color: ("red", 128)})?;         // a colour and an alpha
    qr.as_png(kw! {color: (252, 0, 0)})?;          // RGB
    qr.as_png(kw! {fill: (255, 255, 255, 0)})?;    // RGBA
    Ok(())
}
```

数字だけの文字列は 10 進の整数です。`"000"` は `#000` ではなく `0`（透明な黒）になります。黒にするには `"#000"` と書いてください。

`to_s()` と `save()` は可逆の PNG を書き出します。画像が白黒だけなら 1 ビットのグレースケール、そうでなければ 8 ビットの RGBA です。`file` は常に 1 ビットのグレースケールで書きます（青チャンネルの最上位ビットが立っているピクセルが白）。そのため明るい色は白になることがあります。色を残すには `png.save(path)` を使ってください。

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

## エラー

`QRCode::new`、`checked`、`as_png` は `Result<_, loco_rqrcode::Error>` を返し、これらへの不正な入力は panic ではなくエラーになります。テキスト、ANSI、HTML、SVG のレンダラーは `String` を返します。

| バリアント | 発生する場面 |
|---|---|
| `Error::Argument(message)` | 不正な入力：選んだモードに合わないデータ、範囲外のサイズ |
| `Error::RunTime(message)` | データが収まらない：`size` に対して長すぎる、または `max_size` までのどのサイズにも収まらない |
| `Error::Png(message)` | `as_png` で：未知の色、`resize_exactly_to: 0`、大きすぎるサイズ、`file` 書き込み時の I/O エラー |

`Error` は `#[non_exhaustive]` なので、`match` には `_` のアームが必要です。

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

## テスト

`cargo test` は出力を 3 つの方法で確認します：

- **デコード**：生成したコードはすべて、独立した QR デコーダー [rqrr](https://crates.io/crates/rqrr) で読み戻し、入力、バージョン、誤り訂正レベルが一致しなければなりません。全 40 バージョン × 4 レベルの最大容量（3 つのモードを順に使用）、ランダムな入力 300 件、マルチセグメントのデータを対象にしています。PNG 画像も同じように読み取り、8 つのマスクパターンがすべて現れることも確認します。
- **描画**：各レンダラーの出力を読み戻してモジュール行列と比較し（SVG の path は再度ラスタライズ）、エンコードした PNG は [png](https://crates.io/crates/png) crate でデコードします。
- **スナップショット**：決まったコード、描画、画像の集合に対する SHA-256 で出力を固定しているため、出力が変わるのは意図した変更のときだけです。

## ベンチマーク

`cargo bench`、Intel Core i5-8257U (1.4 GHz)、macOS、Rust 1.98、リリースビルド。レンダラーは 45 バイトの URL（バージョン 6、レベル H）を描画します。

| ケース | 時間 |
|---|---|
| `new("hello")` | 151 µs |
| `new(URL)`, 45 bytes | 658 µs |
| `new`, 1000 bytes, level L | 3.94 ms |
| `to_s` | 24.7 µs |
| `as_ansi` | 45.9 µs |
| `as_html` | 4.60 µs |
| `as_svg` (rect) | 260 µs |
| `as_svg` (path) | 317 µs |
| `as_png` | 11.5 µs |
| `png.to_s()` | 81.8 µs |

## API ドキュメント

[https://docs.rs/loco_rqrcode](https://docs.rs/loco_rqrcode)

## ライセンス

MIT。[rqrcode](https://github.com/whomwah/rqrcode) に着想を得ており、一部は rqrcode、rqrcode_core（Copyright (c) 2008 Duncan Robertson）と chunky_png（Copyright (c) 2010-2019 Willem van Bergen）から派生しています。いずれも MIT です。[LICENSE](https://github.com/tms-vunguyen1/loco_rqrcode/blob/main/LICENSE) を参照してください。

QR コードは株式会社デンソーウェーブの登録商標です。
