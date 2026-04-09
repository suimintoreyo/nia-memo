# nia-memo プロジェクト構造

画像埋め込み対応のシンプルなメモ帳アプリケーション。Rust + egui で構築。

## ディレクトリ構成

```
nia-memo/
├── .cargo/
│   └── config.toml          # ビルド設定 (Windows クロスコンパイル用)
├── .envrc                    # direnv 設定
├── .gitignore
├── Cargo.toml                # 依存関係定義
├── Cargo.lock
├── CLAUDE.md                 # AI アシスタント向け指示
├── README.md
├── flake.nix                 # Nix 開発環境定義
├── flake.lock
├── structure.md              # 本ファイル
└── src/
    └── main.rs               # アプリケーション全体 (単一ファイル構成)
```

## 依存関係

| クレート | バージョン | 用途 |
|----------|-----------|------|
| `eframe` | 0.31 | GUI フレームワーク (ウィンドウ管理・レンダリング) |
| `egui` | 0.31 | 即時モード GUI ライブラリ |
| `image` | 0.25 | 画像デコード (PNG, JPEG, GIF, BMP) |
| `rfd` | 0.15 | ネイティブファイルダイアログ |
| `serde` | 1.0 | シリアライゼーション |
| `serde_json` | 1.0 | JSON シリアライゼーション (.niamemo 形式) |
| `uuid` | 1.0 | ブロック ID 生成 (v4) |

## データモデル

### `ContentBlock` (enum)

ドキュメントの構成要素。JSON タグベースでシリアライズされる。

- `Text { id: BlockId, text: String }` — テキストブロック
- `Image { id: BlockId, path: PathBuf }` — 画像参照ブロック (外部ファイルパス)

### `NiaMemoFile` (struct)

ファイル保存用のシリアライズ構造体。

- `version: u32` — ファイル形式バージョン (現在 1)
- `blocks: Vec<ContentBlock>` — コンテンツブロック列

### `NiaMemo` (struct) — メインアプリケーション状態

- `blocks: Vec<ContentBlock>` — ドキュメント内容
- `file_path: Option<PathBuf>` — 現在のファイルパス (None = 未保存)
- `modified: bool` — 未保存変更フラグ (タイトルに * 表示)
- `texture_cache: HashMap<BlockId, (TextureHandle, [u32; 2])>` — GPU テクスチャキャッシュ

### `BlockId` (型エイリアス)

`String` — UUID v4 文字列

## 主要関数・メソッド

### ユーティリティ関数

| 関数 | 説明 |
|------|------|
| `new_block_id()` | UUID v4 で新しいブロック ID を生成 |
| `new_text_block(text)` | テキストブロックを生成 |
| `new_image_block(path)` | 画像ブロックを生成 |
| `is_image_file(path)` | 拡張子で画像ファイルか判定 |
| `get_or_load_texture(cache, ctx, id, path)` | テクスチャを遅延読み込み・キャッシュ |

### `NiaMemo` メソッド

| メソッド | 説明 |
|----------|------|
| `new(cc)` | コンストラクタ (ライトテーマで初期化) |
| `title()` | ウィンドウタイトル生成 (ファイル名 + 変更マーク) |
| `new_file()` | 新規ドキュメント作成 |
| `open_file()` | ファイルを開く (.niamemo JSON またはプレーンテキスト) |
| `save_file()` | 現在のパスに保存 |
| `save_file_as()` | 名前を付けて保存 |
| `insert_image_dialog()` | 画像挿入ダイアログ |
| `insert_image(path)` | 画像を検証して挿入 |
| `remove_block(idx)` | ブロック削除 (隣接テキストブロックの自動マージ) |

### `eframe::App` 実装

| メソッド | 説明 |
|----------|------|
| `update(ctx, frame)` | メインイベントループ (入力処理・UI レンダリング) |

## アーキテクチャ

### UI 構成

- **トップパネル**: メニューバー (File / Edit)
- **中央パネル**: スクロール可能なテキスト・画像エディタ

### キーボードショートカット

`Ctrl+N` 新規 / `Ctrl+O` 開く / `Ctrl+S` 保存 / `Ctrl+Shift+S` 名前を付けて保存 / `Ctrl+I` 画像挿入

### ファイル形式

- **ネイティブ**: `.niamemo` — JSON 形式 (バージョン付き)
- **互換読み込み**: プレーンテキスト (.txt, .md, .rs, .toml, .json, .nix)

### 画像処理

- 外部ファイルパスとして参照保存 (埋め込みではない)
- 表示時に遅延読み込み → GPU テクスチャとしてキャッシュ
- 最大表示幅 800px (アスペクト比維持で縮小)
- ドラッグ & ドロップ対応

### イベントフロー

```
ユーザー入力 (キーボード / D&D)
  → 入力処理
  → 状態更新
  → ファイル I/O (必要時)
  → UI レンダリング (egui)
  → テクスチャキャッシュ管理
```
