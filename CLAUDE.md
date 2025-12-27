# CLAUDE.md

This file provides guidance to Claude Code (claude.ai/code) when working with code in this repository.

## Build Commands

```bash
cargo build            # Build
cargo run --bin gia    # Run
cargo build --release  # Release build
cargo install --path . # Install as 'gia' command
```

## Architecture

インタラクティブな `git add` を実現するTUIアプリケーション。

### モジュール構成

- **main.rs** - エントリーポイント。git操作とUI選択を組み合わせる
- **git.rs** - Git操作（status取得、diff取得、add実行）
- **ui.rs** - TUI実装（ratatui使用）

### ui.rs の構造

```
App (状態管理構造体)
├── draw()          - 描画
│   ├── draw_file_list() - 左ペイン
│   └── draw_diff()      - 右ペイン
├── handle_input()  - キー入力処理
└── get_diff()      - diffキャッシュ付き取得

RatatuiSelector - 公開インターフェース
└── select_files() - ターミナルセットアップ + メインループ
```

### データフロー

1. `git::get_unstaged_files()` → `Vec<FileEntry>` 取得
2. `RatatuiSelector::select_files()` → ユーザー選択
3. `git::add_files()` → 選択ファイルをステージング

### git status --porcelain 形式

```
XY filename
│└─ ワーキングツリーの状態
└── ステージング領域の状態
```

対象ステータス: ` M`(modified), ` D`(deleted), `??`(untracked)
