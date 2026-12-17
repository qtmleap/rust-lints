# rust-lints

Rust プロジェクト向けの [Dylint](https://github.com/trailofbits/dylint) カスタム Lint プラグイン集と共通設定テンプレートです。TypeScript や Node.js に一切依存せず、純 Rust 環境だけでそのまま使えます。

## 収録プラグイン

### `max_file_lines`
ローカルの `.rs` ソースファイルが上限行数デフォルト `400` 行を超えた場合に `warn` を出します。

## 使い方

### 1. 初回のみツールをインストール

```sh
cargo install cargo-dylint dylint-link
```

### 2. 利用側リポジトリの `Cargo.toml` に追加

```toml
[workspace.metadata.dylint]
libraries = [
  { git = "https://github.com/qtmleap/rust-lints", pattern = "max_file_lines" },
]
```

単一クレートの場合も同様に `[workspace.metadata.dylint]` に記述します。

### 3. 実行

```sh
cargo dylint --all
```

### 4. 上限行数の変更

利用側リポジトリのルートに `dylint.toml` を置くと上限を変更できます。

```toml
[max_file_lines]
threshold = 400
```

## 共通設定テンプレート

- `rustfmt.toml` — `max_width = 120`・インポート整列
- `clippy.toml` — 関数上限 `100` 行・認知複雑度 `25`・引数数 `8`

## ライセンス

[MIT](./LICENSE)
