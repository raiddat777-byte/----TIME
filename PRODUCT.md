# Product

<!-- impeccable:product-schema 1 -->

## Platform

Windows 11 desktop (Vue UI in a Tauri WebView).

## Stack

Tauri v2, Rust, and Vue.

## Product Purpose

Windows 11 の「日付と時刻の設定」ダイアログを、日本語のデスクトップアプリとして再現する。

## Capabilities and Constraints

- 月間カレンダーで日付を選択し、アナログ時計を見ながら時刻を編集できる。
- 確定した日付と時刻はアプリ内にのみ反映し、Windows のシステム日時は変更しない。
- 見た目の基準は提供されたスクリーンショット。Windows の画像素材は同梱せず、図形を描画する。
