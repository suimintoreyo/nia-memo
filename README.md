# nia-memo

シンプルなメモ帳アプリ。テキスト編集に加え、画像の埋め込み表示に対応。

## 機能

- テキスト編集（等幅フォント）
- 画像の挿入・表示（PNG, JPEG, GIF, BMP）
  - メニュー / `Ctrl+I` で画像ファイルを選択
  - ドラッグ&ドロップで挿入
- `.niamemo` 形式での保存・読込（JSON ベース、画像は外部パス参照）
- プレーンテキストファイルの読込にも対応（.txt, .md など）

## キーボードショートカット

| 操作 | ショートカット |
|------|--------------|
| 新規 | `Ctrl+N` |
| 開く | `Ctrl+O` |
| 保存 | `Ctrl+S` |
| 名前を付けて保存 | `Ctrl+Shift+S` |
| 画像挿入 | `Ctrl+I` |

## ビルド

[Nix](https://nixos.org/) の開発環境を使用します。

```bash
# 開発シェルに入る
nix develop

# Linux 向けビルド
cargo build --target x86_64-unknown-linux-gnu

# Windows 向けクロスコンパイル（リリースビルド）
cargo zigbuild --release --target x86_64-pc-windows-gnu
```

### 依存関係

- Rust (stable)
- egui / eframe 0.31
- image 0.25

## ファイル形式

`.niamemo` ファイルは JSON 形式で、テキストブロックと画像ブロックの配列を保持します。

```json
{
  "version": 1,
  "blocks": [
    { "type": "Text", "id": "...", "text": "メモの内容" },
    { "type": "Image", "id": "...", "path": "/path/to/image.png" },
    { "type": "Text", "id": "...", "text": "続きのテキスト" }
  ]
}
```

画像は外部ファイルパスで参照されるため、画像ファイルを移動・削除するとメモ内で表示できなくなります。

## ライセンス

Private
