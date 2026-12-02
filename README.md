# Laravel for Rust vs Laravel (PHP) ベンチマーク

開発体験の差を比較するためのベンチマークです。本番環境での実行性能（スループットやレイテンシ）は測っていません。  

同じ CRUD リソースを [Laravel for Rust](https://laravel.com/rust/docs)（laravel-rust 0.1.4）と Laravel 13.45（PHP 8.4）の両方で書き、0・10・25・50・100個に増やしたときの次の4点を測りました。

- ビルド時間
- 開発ループ（編集してから画面が返るまで）
- テストのビルドと実行の時間
- コード量

1リソースの中身は、モデル、マイグレーション、ファクトリ、7つのリソースアクション、バリデーション、Inertia + React ページ、フィーチャーテスト5件です。どの規模でも、両方の実装で全テスト（100リソースで502件）が通っています。

グラフ付きのレポートは [`report.html`](report.html) です。ダウンロードしてブラウザで開いてください。

## 結果（中央値）

フィーチャーテストは1つのテストバイナリ（`tests/resources/main.rs`）にまとめた構成で測っています。

### 開発ループ: 編集 → 最初のレスポンス

| リソース数 | Rust 合計 | うちビルド | うち起動〜初回応答 | PHP |
|---:|---:|---:|---:|---:|
| 0 | 2.49 s | 1.18 s | 1.29 s | 0.009 s |
| 10 | 3.11 s | 1.54 s | 1.48 s | 0.009 s |
| 25 | 3.74 s | 2.07 s | 1.67 s | 0.010 s |
| 50 | 5.10 s | 3.12 s | 1.96 s | 0.011 s |
| 100 | 8.01 s | 5.56 s | 2.46 s | 0.012 s |

Rust の「起動〜初回応答」は、ビルドしたばかりのバイナリの場合の値です。一度実行したバイナリなら0.02〜0.09秒で起動します。新しい実行ファイルを macOS が初回実行時に検査しているためと考えられます。

### Rust のビルド時間

| リソース数 | アプリのフレッシュビルド | 編集後 `cargo build` | 編集後 `cargo check` | 編集後 `cargo test --no-run` | テスト実行 | バイナリ |
|---:|---:|---:|---:|---:|---:|---:|
| 0 | 1.83 s | 1.19 s | 0.44 s | 2.33 s | 0.39 s（2件） | 131 MB |
| 10 | 4.48 s | 1.56 s | 0.62 s | 3.40 s | 0.77 s（52件） | 146 MB |
| 25 | 9.36 s | 2.18 s | 0.85 s | 4.07 s | 1.82 s（127件） | 163 MB |
| 50 | 15.4〜17.9 s | 2.8〜3.9 s | 1.25 s | 6.05 s | 2.00 s（252件） | 190 MB |
| 100 | 32.09 s | 5.59 s | 2.03 s | 10.92 s | 4.11 s（502件） | 246 MB |

- 依存クレートを含むフルコールドビルドは、0リソースで42秒、100リソースで70秒でした。
- 同じ条件で測り直しても、実行ごとに15〜25%程度ばらつきます。50リソースは3回測った範囲を載せています。
- 「テスト実行」はビルド済みでの2回目の値です。ビルド直後の初回は、macOS の検査のため数秒長くなります。

PHP のテスト実行（`php artisan test`）は、0/10/25/50/100リソースでそれぞれ 0.15/0.87/1.90/3.85/9.14 秒でした。

### テストファイルの置き方（50リソース、252件）

| 構成 | 編集後のテストビルド | 実行（ビルド済み、2回目） |
|---|---:|---:|
| Rust: リソースごとのファイル（52バイナリ） | 61.95 s | 13.91 s |
| Rust: `tests/resources/main.rs` に1バイナリでまとめる | 5.03〜6.68 s | 1.91〜2.00 s |
| PHP: `php artisan test` | – | 3.85〜3.97 s |

Cargo は `tests/` 直下のファイルを1つずつ別バイナリにします。リソースごとにテストファイルを置くと、リンクの回数がそのままテストビルドの時間になります。ファイルごとの構成での0〜50リソースの全データは `results/rust-per-file-0-50.json` にあります。

### コード量（1リソース、空行を除く。React ページは両方同じなので除外）

| 役割 | Rust | PHP |
|---|---:|---:|
| モデル + ファクトリ | 25 | 35 |
| マイグレーション | 12 | 21 |
| ハンドラ / コントローラ + 入力検証 | 40 | 63 |
| テスト5件 | 56 | 51 |
| 合計 | 133（4ファイル） | 170（6ファイル） |

## 計測条件

- Apple M4（10コア）、メモリ 24 GB、macOS
- Rust: rustc 1.99.1、dev プロファイル（`debug = "line-tables-only"`）、sccache 無効、専用の build-dir。macOS 上で直接実行
- PHP: PHP 8.4、Laravel 13.45.0、inertia-laravel 3.8.0、opcache 有効（`revalidate_freq=0`）、`php artisan serve`。Docker（Linux VM）上で実行
- DB: Postgres 17（Docker）。両方のテストが同じサーバーを使用
- 権限ポリシー（Policy）は両方とも省略

## 構成

| パス | 内容 |
|---|---|
| `rust-app/` | 計測の土台にした Laravel for Rust の新規アプリ（`Cargo.lock` で依存を固定） |
| `templates/rust/`, `templates/php/` | 両フレームワークで書いた同じ Post リソース（`__Model__` などは置換用） |
| `templates/php-base/` | 新規 `laravel/laravel` アプリに重ねる Inertia の設定 |
| `gen_rust.py`, `gen_php.py`, `nouns.py` | N 個のリソースを持つアプリを生成 |
| `bench_rust.py` | コールドビルド、アプリのフレッシュビルド、編集後の `build` / `check` / `test --no-run` |
| `bench_devloop.py` | Rust の起動とリクエスト。PHP の編集→レスポンス、`route:list`、テスト |
| `e2e_rust.py` | Rust の編集 → ビルド → 再起動 → 初回応答を通しで計測 |
| `results/` | 生データ（JSON）とログ |

## 再計測

Docker、Rust 1.99 以降、Python 3 が必要です。

```bash
./setup.sh
```

```bash
python3 bench_rust.py rust-app /tmp/rust-bench results/rust.json 0 10 25 50
```

```bash
python3 bench_devloop.py /tmp/rust-bench results/devloop.json 0 10 25 50
```

```bash
python3 e2e_rust.py /tmp/rust-bench results/e2e_rust.json 0 10 25 50
```

`setup.sh` は次の準備をします。

- Postgres コンテナ `bench-pg` を起動する
- PHP イメージ `bench-php` をビルドする
- PHP の土台アプリをボリューム `bench-php-app` に作る
- `rust-app/.env` を作る

`bench_rust.py` は sccache を無効にし、専用の build-dir を使うので、`~/.cargo/build/laravel-rust` の共有キャッシュには触れません。

## ライセンス

ベンチマークのコードは MIT ライセンスです（[LICENSE](LICENSE)）。`rust-app/` は Laravel for Rust のアプリ雛形で、[rust-app/LICENSE.md](rust-app/LICENSE.md) の MIT ライセンスに従います。
