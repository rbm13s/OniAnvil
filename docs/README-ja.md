<div align="center">

<img src="assets/icon_256x256.jpg" alt="OniAnvil ロゴ" width="128" height="128" style="border-radius: 24px;" />

# OniAnvil

**ゲーム対応アトラスを中心に構築されたピクセルスプライト＆オニオンスキン・アニメーションスタジオ**

[![Build & Release](https://github.com/rbm13s/OniAnvil/actions/workflows/build.yml/badge.svg)](https://github.com/rbm13s/OniAnvil/actions/workflows/build.yml)
[![Downloads](https://img.shields.io/github/downloads/rbm13s/OniAnvil/total?logo=github&color=blue)](https://github.com/rbm13s/OniAnvil/releases)
[![Rust](https://img.shields.io/badge/Rust-2021_Edition-orange?logo=rust)](https://www.rust-lang.org/)
[![GUI](https://img.shields.io/badge/GUI-egui_%2F_eframe_0.37-blue)](https://github.com/emilk/egui)
[![Renderer](https://img.shields.io/badge/Renderer-wgpu-green)](https://wgpu.rs/)
[![Languages](https://img.shields.io/badge/Languages-37_Locales-purple)](#11-クラシックな操作性35種のテーマ37言語クラッシュ復旧)
[![Platform](https://img.shields.io/badge/Platform-Windows_%7C_Linux_%7C_macOS_%7C_Web-0078D6)](#はじめに)
[![Web Demo](https://img.shields.io/badge/Online_App-Try_in_Browser_(Experimental)-yellow?logo=webassembly)](https://rbm13s.github.io/OniAnvil/app/?lang=ja)
[![License: MIT](https://img.shields.io/badge/License-MIT-yellow.svg)](../LICENSE)

<br/>

👉 **[🚀 ブラウザで OniAnvil を試す (WebAssembly)](https://rbm13s.github.io/OniAnvil/app/?lang=ja)** *(⚠️ 実験的ビルド：WebGL/WASM の制限や不具合が含まれる場合があります)* • **[🌐 公式ドキュメントサイト](https://rbm13s.github.io/OniAnvil/ja.html)**

<br/>

**Languages / Языки / Мови / Sprachen / 语言:**<br/>
[English](../README.md) •
[Русский](README-ru.md) •
[Українська](README-uk.md) •
[Беларуская](README-be.md) •
[Қазақша](README-kk.md) •
[ქართული](README-ka.md) •
[Հայերեն](README-hy.md) •
[Azərbaycan](README-az.md) •
[Oʻzbekcha](README-uz.md) •
[Deutsch](README-de.md) •
[Français](README-fr.md) •
[Español](README-es.md) •
[Italiano](README-it.md) •
[Português](README-pt.md) •
[Polski](README-pl.md) •
[Čeština](README-cs.md) •
[Slovenčina](README-sk.md) •
[Slovenščina](README-sl.md) •
[Български](README-bg.md) •
[Српски](README-sr.md) •
[Hrvatski](README-hr.md) •
[Nederlands](README-nl.md) •
[Dansk](README-da.md) •
[Norsk](README-no.md) •
[Svenska](README-sv.md) •
[Suomi](README-fi.md) •
[Eesti](README-et.md) •
[Latviešu](README-lv.md) •
[Lietuvių](README-lt.md) •
[Magyar](README-hu.md) •
[Română](README-ro.md) •
[Türkçe](README-tr.md) •
[Ελληνικά](README-el.md) •
[简体中文](README-zh-cn.md) •
[繁體中文](README-zh-tw.md) •
**日本語** •
[한국어](README-ko.md)

</div>

---

## 目次

- [はじめに](#はじめに-1)
- [主な特徴一覧](#主な特徴一覧)
- [スクリーンショット＆ビジュアルツアー](#スクリーンショットビジュアルツアー)
- [全ツールリファレンス（18ツール）](#全ツールリファレンス18ツール)
- [機能ドキュメント](#機能ドキュメント)
  - [1. アトラスファースト設計＆ロックインなしの保存形式](#1-アトラスファースト設計ロックインなしの保存形式)
  - [2. レイヤーグループ、16種類の描画モード、クリッピングマスク＆タイムライン](#2-レイヤーグループ16種類の描画モードクリッピングマスクタイムライン)
  - [3. リアルタイムアニメーションプレビュー＆フルスクリーンモード](#3-リアルタイムアニメーションプレビューフルスクリーンモード)
  - [4. オニオンスキン＆中割フレーム生成](#4-オニオンスキン中割フレーム生成)
  - [5. リファレンス下絵＆「下絵をスプライトにベイク」](#5-リファレンス下絵下絵をスプライトにベイク)
  - [6. プロシージャル VFX＆アニメーションジェネレーター](#6-プロシージャル-vfxアニメーションジェネレーター)
  - [7. 高精度選択、RotSprite＆Scale2x](#7-高精度選択rotsprite-scale2x)
  - [8. ピクセルフィルター、ライブ FX＆実験的ペンメニュー](#8-ピクセルフィルターライブ-fx実験的ペンメニュー)
  - [9. パレット管理、キャラクタースキン＆カラーランプ](#9-パレット管理キャラクタースキンカラーランプ)
  - [10. スマートアトラスパッキング、.aseprite 相互変換＆ゲームエンジン出力](#10-スマートアトラスパッキングaseprite-相互変換ゲームエンジン出力)
  - [11. クラシックな操作性、35種のテーマ、37言語＆クラッシュ復旧](#11-クラシックな操作性35種のテーマ37言語クラッシュ復旧)
  - [12. タイルマップ＆タイルセットスタジオ](#12-タイルマップタイルセットスタジオ)
  - [13. 内蔵デスクトップ MCP サーバー（40種の AI エージェントツール＆PNG ビジョン）](#13-内蔵デスクトップ-mcp-サーバー40種の-ai-エージェントツールpng-ビジョン)
- [操作方法＆キーボードショートカット](#操作方法キーボードショートカット)
- [導入方法](#はじめに)
  - [スタンドアロンバイナリ](#スタンドアロンバイナリ)
  - [ソースからのビルド](#ソースからのビルド)
- [ファイル形式＆コンパニオン構造](#ファイル形式コンパニオン構造)
- [コントリビュート＆謝辞](#コントリビュート謝辞)
- [ライセンス](#ライセンス免責事項)

---

## はじめに

**OniAnvil**（***Oni**on-Skinning + **Anvil** Sprite Forge に由来*）は、Rust で書かれた高速・オープンソースのドット絵＆スプライトアニメーションスタジオです。Windows、Linux、macOS Universal 上でハードウェアアクセラレーション（`wgpu`）によりネイティブ動作するほか、WebAssembly（`glow`）を通じてモダンブラウザ上でもインストール不要で動作します。

多くのスプライトエディターは、アニメーションをゲームエンジンへ渡す前に統合・スライス・再パックしなければならない独立したレイヤーとして扱います。**OniAnvil はアトラスファーストで動作します：**スプライトシートテクスチャ（`atlas_rgba`）こそが唯一の真実のソースです。フレーム、レイヤーグループ、描画モード、アニメーションタグ、9スライス余白、ゲームプレイ用ソケットは常にアトラスと同期し続けます。

## 主な特徴一覧

- **クラシックで集中できるインターフェース**：馴染み深いワークスペース配置（左にアイコン優先の18ツール、中央にキャンバス、右にライブプレビューとパレット、下にマルチトラックタイムライン）、<kbd>Tab</kbd> フォーカスモード、検索可能な**コマンドパレット**、競合検出付きの完全なショートカット再割り当て。
- **高速・軽量・マルチプラットフォーム**：Rust による瞬時の起動、インクリメンタルなピクセルパーフェクト描画、**Windows / Linux（`.tar.gz` & `.deb`）/ macOS Universal / ブラウザ（WASM）**対応、**37のネイティブ言語**、**35種の WCAG AA 準拠テーマ**。
- **オニオンスキン＆中割フレーム生成**：マルチフレームの残像表示（前後フレームの色分け、不透明度減衰、ループ折り返し）と **4種類のフレーム補間モード**（*ピクセルフロー*、*コヒーレントモーション*、*ディザモーフ*、*クロスディゾルブ*）。
- **リファレンス下絵＆柔軟なスケッチラスタライザー**：PNG/JPEG/WebP の下絵をトレース（`1:1 ピクセル`、拡大縮小、回転、不透明度）できるほか、**7種類のサンプリングモード**、**10種類のディザリングアルゴリズム**、クロマキー背景透過を使ってコンセプトアートや AI 画像を鮮明なドット絵に直接変換できます。
- **プロシージャル VFX・2.5D ライティング＆物理ジェネレーター**：アクションポイント追従付きのシームレスループ**炎・VFXジェネレーター**、**クロス物理 FX**、**2.5D ライト＆テクスチャエンジン**（ペイント可能な深度/発光/傾斜マップとパレット吸着対応の最大4灯カラーライト）、**スプライト衝突物理パーティクル**、**スタイル付きピクセルテキスト**、**斬撃アーク**、*ヒットフラッシュ*、*残像*、*オートアイドル*、*カラーサイクリング*、*地面の影*、ライブプレビュー付き**ラップオフセット（Offset Canvas with Wrap）**。
- **タイルマップ＆タイルセットスタジオ**：ピクセルレイヤーとタイルマップを相互変換、`タイル` / `ピクセル` モードを切り替え（タイルピクセルの編集がマップ上の全インスタンスに即時反映）、タイルブラシの反転/回転（`水平`/`垂直`/`90°`）、タイルの重複排除（対称一致対応の`重複を統合`、`未使用を削除`）、タイルセットシートまたは JSON 出力に対応。
- **プロ仕様レイヤースタック、`.aseprite` 相互変換＆ WebM 出力**：ネスト可能な**レイヤーグループ**、**16種類の描画モード**、**クリッピングマスク**、フレームごとの**セル不透明度**、バイナリ `.aseprite` / `.ase` の**インポート＆エクスポート**、純 Rust 製 **WebM 動画出力**、スマートアトラス重複排除、Godot `.tres`、`APNG`、`GIF`、`.ico`/`.cur`、一括 `.zip` 出力に対応。
- **内蔵デスクトップ MCP サーバー（40種の AI ツール）**：ローカル `127.0.0.1:7842/mcp` の Model Context Protocol サーバーが **40種類のツール**、**PNG ビジョン**、バックグラウンドブリッジ、オプションの Bearer トークン認証、完全な Undo/Redo を提供し、AI エージェント（Claude、Cursor、Antigravity）が安全にスプライトを検査・描画・アニメーション・書き出し可能。
- **内蔵の安全性**：クラッシュ復旧機能付きのノンブロッキング **45秒バックグラウンド自動保存**、アトミックな `.png` + `.onianvil.json` 保存、マルチタブドキュメント、**履歴一覧（ビジュアルヒストリー）**による元に戻す/やり直し。

---

## スクリーンショット＆ビジュアルツアー

> 🎬 **オンラインで動画デモを見る：** ワークフロー、ツール、ジェネレーターの全8本のインタラクティブ HTML5 プレーヤーは **[rbm13s.github.io/OniAnvil/ja.html#videos](https://rbm13s.github.io/OniAnvil/ja.html#videos)**（または [`video/`](video) フォルダ）で視聴できます：
> [ワークフロー＆オニオンスキン](https://rbm13s.github.io/OniAnvil/video/demo_workflow.mp4) • [下絵をスプライトにベイク](https://rbm13s.github.io/OniAnvil/video/demo_bake_sketch.mp4) • [中割フレーム生成](https://rbm13s.github.io/OniAnvil/video/demo_inbetween.mp4) • [炎 VFX](https://rbm13s.github.io/OniAnvil/video/demo_vfx_generate_fire.mp4) • [斬撃アーク](https://rbm13s.github.io/OniAnvil/video/demo_vfx_generate_arc.mp4) • [プロシージャルアニメーション](https://rbm13s.github.io/OniAnvil/video/demo_vfx_generate_procedural.mp4) • [3×3 タイル＆対称描画](https://rbm13s.github.io/OniAnvil/video/demo_tiled_symmetry.mp4) • [ベジェ曲線](https://rbm13s.github.io/OniAnvil/video/demo_curve.mp4)

<div align="center">

### 1. メインキャンバス＆スタジオワークスペース
*ハードウェアアクセラレーション対応ビューポート、マルチトラックタイムライン、リアルタイムライブプレビュー、パレットスウォッチ、高精度ツールバーを備えた高パフォーマンスなピクセルワークスペース。*

<p align="center">
  <img src="screenshots/main.png" alt="OniAnvil メインワークスペース ダーク" width="950" /><br/><br/>
<img src="screenshots/main_light.png" alt="OniAnvil メインワークスペース ライト" width="950" />
</p>

<br/><br/>

### 2. マルチトラック・アニメーションタイムライン
*階層化されたレイヤートラック（`V1, V2...`）、リンクフレームセル（`🔗`）、保持倍率、色分けされたアニメーションタグを備えたノンリニア・マルチトラックタイムライン。*

<p align="center">
  <img src="screenshots/timeline.png" alt="OniAnvil マルチトラックタイムライン" width="950" />
</p>

<br/><br/>

### 3. 高精度ツール＆アクションツールバー
*1列・2列ドック切替可能なアイコン優先の18ツール群（`34×28` アイコンボタン＆ツールチップ）と、ブラシサイズ、ピクセルパーフェクト、透明度保護、対称描画（水平、垂直、4方向、対角、8×）、表示切替を備えたクリーンなコンテキストツールバー。*
<p align="center">
  <img src="screenshots/toolbar.png" alt="OniAnvil アクションツールバー" width="750" /><br/><br/>
  <img src="screenshots/tools.png" alt="OniAnvil 2列ツールパネル" />
</p>

<br/><br/>

### 4. リアルタイム・ライブアニメーション＆フルスクリーンプレビュー
*タグフィルタリング、逆再生/ピンポン再生、可変 FPS、ズーム/スクロール操作を備えた専用ライブ再生ドックと、クリッピング対応のフルスクリーンスプライトプレビュー（`ウィンドウに合わせる` / ズーム）。*
<p align="center">
  <img src="screenshots/live_preview.png" alt="OniAnvil ライブプレビュー" />
  &nbsp;&nbsp;
  <img src="screenshots/live_preview_scroll_test.png" alt="OniAnvil ライブプレビュー ズーム" />
  &nbsp;&nbsp;
  <img src="screenshots/fullscreen_preview.png" alt="フルスクリーンスプライトプレビュー" />
</p>

<br/><br/>

### 5. パレット管理、スワップ＆カラーランプ
*前景色/背景色スウォッチ、2点間の自動カラーランプ生成、名前付きパレットスキンの切り替えを備えた包括的なカラーエンジン。*

<p align="center">
  <img src="screenshots/palette_and_swaps.png" alt="OniAnvil パレットとスワップ" />
</p>

<br/><br/>

### 6. リファレンス下絵トレース＆高度な「下絵をスプライトにベイク」
*変形コントロール、パレットスナップ付きスマートカラーサンプリング、マルチフレームのオニオンスキン表示を備えたコンセプトスケッチ・写真の下絵/オーバーレイ機能。*

<p align="center">
  <img src="screenshots/sketch_and_onion_skin.png" alt="OniAnvil 下絵とオニオンスキン" />
</p>

<br/>

#### 下絵をスプライトにベイク（コンセプト＆AIアート・ラスタライザー）
*下絵や AI イラストを鮮明なドット絵に直接変換します。7種類の高精度サンプリング（最頻色、中央値、コントラスト優先、最大彩度、ガウス、領域平均、中心点）、輪郭エッジ保護付きの10種類のディザリング（Bayer 2×2/4×4/8×8、Floyd-Steinberg、Atkinson、Burkes、Sierra Lite、Stucki、ブルーノイズ、スキャンライン）、クロマキー背景透過（ドット絵化後・元画像のどちらからのサンプリングにも対応）を搭載。*

<p align="center">
  <img src="screenshots/Bake_sketch_to_sprite_1.png" alt="下絵をスプライトにベイク モーダル" />
  &nbsp;&nbsp;&nbsp;&nbsp;
  <img src="screenshots/Bake_sketch_to_sprite_2.png" alt="ベイク ライブプレビュー" />
</p>

<p align="center">
  <img src="screenshots/Bake_sketch_to_sprite_sampling.png" alt="サンプリングモード" />
  &nbsp;&nbsp;
  <img src="screenshots/Bake_sketch_to_sprite_dithering.png" alt="10種類のディザリングモード" />
  &nbsp;&nbsp;
  <img src="screenshots/Bake_sketch_to_sprite_background_removal_and_clolor_tuning.png" alt="背景透過とカラー調整" />
</p>

<br/><br/>

### 7. ピボットポイント＆コリジョン・アクションポイント
*インタラクティブなキャンバスギズモを使用して、スプライトの原点中心やカスタムの名前付きゲームプレイ座標（武器アンカー、発射口、頭部、足元など）を定義します。*

<p align="center">
  <img src="screenshots/pivot_and_action_points.png" alt="OniAnvil ピボットとアクションポイント" />
</p>

<br/><br/>

### 8. スプライトシートスライサー、9グリッド＆インタラクティブ 9スライスプレビュー
*自動スプライト境界検出スライサー、9スライス UI マージン設定、ワンクリック JSON コピー付きのインタラクティブ 9スライス伸縮プレビュー。*
<p align="center">
  <img src="screenshots/slicer.png" alt="OniAnvil シートスライサー" />
  &nbsp;&nbsp;
  <img src="screenshots/3x3.png" alt="OniAnvil 9スライス設定" />
  &nbsp;&nbsp;
  <img src="screenshots/nine_slice_preview.png" alt="インタラクティブ 9スライスプレビュー" />
</p>

<br/><br/>

### 9. リアルタイム画像 FX＆ピクセルフィルター（ライブプレビュー付き）
*すべてのエフェクトダイアログはライブキャンバスプレビュー、スポイト、トーンカーブ/ポスタリゼーション/彩度低下/デスペックルのピクセルフィルター、非破壊キャンセルに対応しています。*
<p align="center">
  <img src="screenshots/pixel_filters.png" alt="ピクセルフィルター" />
  &nbsp;&nbsp;&nbsp;&nbsp;
  <img src="screenshots/outline_generator.png" alt="アウトラインジェネレーター" />
</p>
<p align="center">
  <img src="screenshots/replace_color.png" alt="色の置換" />
  &nbsp;&nbsp;&nbsp;&nbsp;
  <img src="screenshots/hue_saturation_contrast.png" alt="色相・彩度・コントラスト" />
</p>
<p align="center">
  <img src="screenshots/matrix_filter.png" alt="畳み込み行列フィルター" />
  &nbsp;&nbsp;&nbsp;&nbsp;
  <img src="screenshots/remap_to_palette.png" alt="パレットにリマップ" />
</p>

<br/><br/>

### 10. プロシージャル VFX＆アニメーションジェネレーター
*アクションポイント追従付きのシームレスな炎/煙/プラズマ、ヒットフラッシュ / 残像 / オートアイドル / カラーサイクリング / 地面の影、斬撃アーク、ライブプレビュー付きラップオフセット。*
<p align="center">
  <img src="screenshots/fire_generator.png" alt="炎・VFXジェネレーター" />
  &nbsp;&nbsp;&nbsp;&nbsp;
  <img src="screenshots/proc_anim.png" alt="プロシージャルアニメーションジェネレーター" />
</p>
<p align="center">
  <img src="screenshots/slash_arc.png" alt="斬撃アーク生成" />
  &nbsp;&nbsp;&nbsp;&nbsp;
  <img src="screenshots/offset_wrap.png" alt="ラップオフセット" />
</p>

<br/><br/>

### 11. キャンバスグリッド＆背景モード
*ピクセルグリッド、タイルグリッド、暗い市松模様、明るい市松模様、カスタム単色背景をシームレスに切り替えられます。*
<p align="center">
  <img src="screenshots/grid_and_dark_checkerboard.png" alt="グリッドと暗い市松模様" />
  &nbsp;&nbsp;
  <img src="screenshots/no_grid_light_checkerboard.png" alt="明るい市松模様" />
  &nbsp;&nbsp;
  <img src="screenshots/custom_solid_background.png" alt="カスタム単色背景" />
</p>

<br/><br/>

### 12. 新規プロジェクト作成ウィザード
*プロジェクト作成時にキャンバスサイズ、フレーム数、列グリッドレイアウトを設定し、20種類以上のレトロパレットから選択できます。*
<p align="center">
  <img src="screenshots/new_project.png" alt="新規プロジェクトウィザード" />
  &nbsp;&nbsp;&nbsp;&nbsp;
  <img src="screenshots/new_project_palettes.png" alt="新規プロジェクトのパレット" />
</p>

<br/><br/>

### 13. 35種類のレトロ＆モダンテーマ
*DaisyUI 風のカラードットスウォッチ、コンパクトなスクロール対応ドロップダウン、スタジオダーク/ライト、CRT アンバー/グリーン/シアン蛍光、クラシックゲーム機（PlayStation 1、ゲームボーイ、スーパーファミコン、ドリームキャスト、メガドライブ）、デザイナーズテーマを収録。*
<p align="center">
  <img src="screenshots/themes.png" alt="テーマメニュー" />
  &nbsp;&nbsp;
  <img src="screenshots/crt_orange_theme.png" alt="CRT アンバーテーマ" />
  &nbsp;&nbsp;
  <img src="screenshots/psx_theme.png" alt="PSX テーマ" />
</p>

<br/><br/>

### 14. メニューシステム、コマンドパレット＆ショートカット設定
*アイコン整列されたコンパクトなトップメニュー（`ファイル`、`編集`、`選択`、`フィルター`、`ペン`、`生成`、`表示`、`言語`、`ヘルプ`）、検索可能なコマンドパレット、競合保護付きの完全なショートカットカスタマイズ、1画面グループ化ショートカット一覧。*
<p align="center">
  <img src="screenshots/file_menu.png" alt="ファイルメニュー" />
  <img src="screenshots/edit_menu.png" alt="編集メニュー" />
  <img src="screenshots/select_menu.png" alt="選択メニュー" />
  <img src="screenshots/filters_menu.png" alt="フィルターメニュー" />
  <img src="screenshots/pen_menu.png" alt="ペンメニュー（実験的）" />
  <img src="screenshots/generate_menu.png" alt="生成メニュー" />
  <img src="screenshots/view_menu.png" alt="表示メニュー" />
</p>
<p align="center">
  <img src="screenshots/command_palette.png" alt="コマンドパレット" />
  &nbsp;&nbsp;&nbsp;&nbsp;
  <img src="screenshots/configure_hotkeys.png" alt="ショートカット設定" />
</p>
<p align="center">
  <img src="screenshots/help.png" alt="キーボードショートカットヘルプ" />
</p>

<br/><br/>

### 15. 9グリッド・キャンバスリサイズ（アンカー固定）
*インタラクティブな9点方向アンカーグリッド（<kbd>Ctrl</kbd> + <kbd>Alt</kbd> + <kbd>C</kbd>）により、任意の象限または中央にピクセル内容を固定してキャンバスを拡張・トリミングできます。*
<p align="center">
  <img src="screenshots/canvas_size.png" alt="9グリッドキャンバスリサイズ" />
</p>

<br/><br/>

### 16. アニメーション中割フレーム生成＆モーション合成
*ライブ再生プレビュー付きで4種類のモーションアルゴリズム（ピクセルフローのベクトル変位、コヒーレントモーションの剛体クラスター追跡、ディザモーフィング、クロスディゾルブ）を用いて中割フレームを合成します。*
<p align="center">
  <img src="screenshots/Generate_Inbetween_Frames_experimental.png" alt="中割フレーム生成モーダル" />
</p>

</div>

---

## 全ツールリファレンス（18ツール）

OniAnvil には18種類の高精度な描画、ブラシ、図形、選択、メタデータツールが搭載されています。アイコンはオープンソースの **Font Awesome Free** を使用しています *(アイコン: CC BY 4.0、フォント: SIL OFL 1.1)*。

| ツール | アイコン | ショートカット | ブラシサイズ | ピクセルパーフェクト | 説明 |
|:---|:---:|:---:|:---:|:---:|:---|
| **鉛筆** | ✏️ | <kbd>B</kbd> | 1..32 px | 対応 | インクリメンタルな**ピクセルパーフェクト**角丸め処理、選択範囲からのカスタムスタンプブラシ（<kbd>Ctrl</kbd>/<kbd>Cmd</kbd>+<kbd>B</kbd>）、スタンプ回転を備えた主要描画ツール。 |
| **消しゴム** | 🧹 | <kbd>E</kbd> | 1..32 px | 対応 | ピクセルを透明（`[0, 0, 0, 0]`）に消去。1px でのピクセルパーフェクトおよび右クリックでの色置換に対応。 |
| **スポイト** | 💉 | <kbd>I</kbd> / <kbd>Alt</kbd> | 1 px | 非対応 | 左クリックで前景色、右クリックで背景色をキャンバス・レイヤー・リファレンス下絵から抽出。 |
| **塗りつぶし** | 🪣 | <kbd>G</kbd> | なし | 非対応 | 色の許容量（`0..=255`）や選択範囲境界を指定できるキュー方式 BFS 塗りつぶし。 |
| **グラデーション** | 🌈 | <kbd>G</kbd> *(切替)* | なし | 非対応 | プリセットおよび Bayer/ディザリング対応の、前景色・背景色間の線形・放射状・角度グラデーション。 |
| **直線** | 📏 | <kbd>L</kbd> | 1..16 px | 非対応 | ライブドラッグプレビューと <kbd>Shift</kbd> による 45°/90° 角度固定を備えたブレゼンハム直線ツール。 |
| **曲線** | 〰️ | <kbd>C</kbd> | 1..16 px | 対応 | 3クリック式の2次ベジェ曲線（1px でのピクセルパーフェクト対応）。 |
| **長方形** | ⬜ | <kbd>U</kbd> | 1..16 px | 非対応 | 輪郭線または塗りつぶしの長方形。<kbd>Shift</kbd> を押しながらで 1:1 正方形。 |
| **楕円** | ⭕ | <kbd>O</kbd> | 1..16 px | 非対応 | 中点楕円・正円描画。<kbd>Shift</kbd> を押しながらで真円。 |
| **ディザブラシ** | 🏁 | <kbd>D</kbd> | 1..32 px | 非対応 | 前景色と背景色を交互に配置する市松模様ディザパターンで描画。 |
| **シェーディング** | 🌓 | <kbd>S</kbd> | 1..32 px | 非対応 | アクティブなパレットのカラーランプに沿って段階的に明るく（覆い焼き）・暗く（焼き込み）陰影付け。 |
| **スプレー** | 💨 | <kbd>Y</kbd> | 1..32 px | 非対応 | 密度・半径を調整可能なランダムピクセルスプレー。タイリング表示でのラップ描画に対応。 |
| **指先** | 👆 | <kbd>K</kbd> | 1..32 px | 非対応 | 乗算済みアルファ対応で境界に暗い滲みが出ないピクセル指先ぼかしツール。 |
| **散布** | ✨ | <kbd>J</kbd> | 1..32 px | 非対応 | ブラシやカスタムスタンプをジッターと回転を加えながらストロークに沿って散布。 |
| **矩形選択** | ⬚ | <kbd>M</kbd> | なし | 非対応 | マーチングアンツ表示の矩形選択。追加/減算/交差修飾キーおよびドラッグ移動に対応。 |
| **なげなわ選択** | ➰ | <kbd>Q</kbd> | なし | 非対応 | 自己交差ループでも非ゼロワインディング則でフレーム内にクリッピング塗りつぶしされるフリーハンド多角形選択。 |
| **自動選択** | 🪄 | <kbd>W</kbd> | なし | 非対応 | 調整可能な RGB 許容量による隣接または全体の色選択。 |
| **ピボット＆アクション** | 🎯 | <kbd>P</kbd> | なし | 非対応 | スプライト原点（`0..=fw`, `0..=fh`）および名前付きゲームプレイ用アクションポイント（`weapon`, `head`, `emitter` 等）の配置。 |

---

## 機能ドキュメント

### 1. アトラスファースト設計＆ロックインなしの保存形式

OniAnvil では、マスタテクスチャアトラス（`atlas_rgba`）がゲームエンジンに読み込まれる実際のスプライトシートテクスチャそのものを表します：
- **フレームモード（`1`）**：単一のアクティブフレームに集中して編集し、アトラス上のセルを即座に更新します。
- **アトラスモード（`2`）**：スプライトシート全体のグリッドを表示し、全体の整列確認や一括編集を行えます。
- **デュアル・コンパニオン保存**：プロジェクトは標準の可逆 `.png` スプライトシートと、レイヤーグループ、描画モード、タグ、保持倍率、ピボット、9スライス余白、パレットスキンを格納する軽量な `.onianvil.json` サイドカーファイルとして保存されます。
- **9グリッド・キャンバスリサイズ、再グリッド化＆自動トリミング**：9方向のアンカー基準でキャンバスを拡張・トリミング（<kbd>Ctrl</kbd>+<kbd>Alt</kbd>+<kbd>C</kbd>）したり、`編集` メニューからグリッド寸法の再設定や余白の自動トリミングを行えます。

### 2. レイヤーグループ、16種類の描画モード、クリッピングマスク＆タイムライン

下部のタイムラインは NLE スタイルのフレームトラックとプロ仕様の合成機能を統合しています：
- **レイヤーグループ＆階層**：インデント/アウトデント操作でレイヤーを折りたたみ可能なフォルダに整理。
- **16種類の描画モード、クリッピングマスク＆セル不透明度**：通常、乗算、スクリーン、オーバーレイ、比較（暗）、比較（明）、覆い焼きカラー、焼き込みカラー、ハードライト、ソフトライト、差の絶対値、除外、色相、彩度、カラー、輝度で合成。下のレイヤーでのクリッピングや、トラックを複製せずフレーム単位でセル不透明度を調整可能。
- **トラック＆フレーム操作**：表示/非表示、編集ロック、下へ結合、保持倍率（`2×`, `3×`）、リンクフレームセル（`🔗`）、色分けされたアニメーションタグ（`idle`, `walk`, `attack`）、順再生 / 逆再生 / ピンポン再生（`1..=120` FPS）。

### 3. リアルタイムアニメーションプレビュー＆フルスクリーンモード

- **ライブプレビュードック**：キャンバスのズームやパンとは独立して再生し、タグフィルタリング、可変速度、ズーム/スクロール操作、同期されたビューポート背景（暗い/明るい市松模様、カスタム単色、マゼンタ `#FF00FF`）に対応。
- **フルスクリーンスプライトプレビュー**：`ウィンドウに合わせる` / ズーム表示でシルエットとアニメーションのタイミングを確認できる専用の集中プレビューモーダル。

### 4. オニオンスキン＆中割フレーム生成

- **高度なオニオンスキン**：前後フレーム独立の色付け、不透明度減衰カーブ、先頭フレームと最終フレーム間のループ折り返し、<kbd>Space</kbd> キーによるクイックピーク表示。
- **中割フレーム生成（実験的）**：2つのキーポーズ間に **4種類のモーションアルゴリズム**で中割フレームを生成します：
  - **ピクセルフロー**（ベクトル変位軌跡）、
  - **コヒーレントモーション**（輪郭を保つ剛体クラスター追跡）、
  - **ディザモーフ**（順序付き Bayer 遷移）、
  - **クロスディゾルブ**（滑らかなアルファブレンド）、
  双方向 / 順方向 / 逆方向モード、アクティブレイヤーのみ / 全レイヤー対象、インタラクティブな再生プレビューに対応。

### 5. リファレンス下絵＆「下絵をスプライトにベイク」

- **リファレンスレイヤー**：PNG、JPEG、WebP 画像を下絵またはオーバーレイとして読み込み、ズーム、オフセット、回転、不透明度、`1:1 ピクセル` 切替、パレットスナップ付きスポイト抽出を利用可能。
- **下絵をスプライトにベイク**：**7種類のサンプリングモード**（*最頻色*、*中央値*、*コントラスト優先*、*最大彩度*、*ガウス*、*領域平均*、*中心点*）、輪郭エッジ保護付きの **10種類のディザリングアルゴリズム**（*Bayer 2×2/4×4/8×8*、*Floyd-Steinberg*、*Atkinson*、*Burkes*、*Sierra Lite*、*Stucki*、*ブルーノイズ*、*スキャンライン*）、クロマキー背景透過（元画像またはドット絵化後の画像に対する塗りつぶし/全体透過）、コントラスト/彩度調整でコンセプトアートや AI 画像を鮮明なドット絵に変換。

### 6. プロシージャル VFX＆アニメーションジェネレーター

- **炎・VFXジェネレーター**：プリセット、ディザリング、風/乱流スライダー、`アクションポイント` 発生源追従、新レイヤーへのワンクリックベイクを備えたシームレスループの炎・煙・プラズマ生成。
- **クロス物理 FX（Cloth Physics FX）**：5種類のプリセット、プレビュー上への直接インタラクティブピン配置、風/波/突風の物理シミュレーション、動的なシワ陰影、パレット吸着、`4/6/8/12/16` フレームのシームレスループベイクでマント、旗、バナー、髪、スカートをアニメーション化。
- **2.5D ライト＆テクスチャエンジン**：自動ベベルおよびペイント可能な深度/レリーフ/傾斜マップ（`隆起`、`平坦`、`深部`、`発光`、`傾斜`）、アクティブパレットに厳密量子化された**最大4灯のドラッグ可能なカラーライト**、5種類のプロシージャル微細凹凸テクスチャ（`石材`、`金属`、`木材`、`レンガ`、`鱗`）、`静的 / 周回 / スイープ / パルス` のシームレス光ループベイク。
- **スプライト衝突物理パーティクルジェネレーター**：6種類のプリセット（`火花`、`雨`、`雪`、`埃`、`スライム`、`火の粉`）、4種類のエミッター（`点`、`線`、`円`、`スプライトエッジ`）、不透明なスプライト輪郭と床に対するサブステップピクセル衝突＆法線バウンス、3色ライフグラデーション、パレット吸着、シームレスループベイク。
- **スタイル付きピクセルテキスト**：純 Rust 製のピクセルパーフェクト・ビットマップフォント3種（ラテン文字＆キリル文字完全対応の `Classic 5×7`、`Compact 3×5`、`Bold 7×7`）、5種類のスタイルプリセット（`Arcade Gold`、`RPG Dialog`、`Cyber Neon`、`Damage Pop`、`Stone Carved`）、Bayer 2×2 ディザ付きグラデーション、アウトライン、ドロップシャドウ、オプションのウェーブアニメーション。
- **プロシージャルアニメーションジェネレーター**：*ヒットフラッシュ*、*残像*、*オートアイドル*、*カラーサイクリング*、*地面の影* アニメーションをアトラスへ直接生成。
- **斬撃アーク生成**：スイープ角度、太さ、フェードをカスタマイズ可能な近接武器の斬撃アークを合成。
- **ラップオフセット**：シームレスタイル作成のため、ライブプレビュー付きでキャンバスピクセルを水平/垂直方向にループ移動。

### 7. 高精度選択、RotSprite＆Scale2x

- **選択ツール群**：矩形選択、非ゼロワインディング走査線ポリゴンなげなわ、自動選択、拡大 / 縮小 / 境界線（円形、正方形、ひし形）、選択範囲の反転、削除、フレームを跨いだクリップボードのコピー/切り取り/貼り付け。
- **ピクセル保持変形**：**RotSprite** またはニアレストネイバーによる任意角度回転（<kbd>Ctrl</kbd>+<kbd>Shift</kbd>+<kbd>R</kbd>）およびボケのない **Scale2x** 拡大。
- **キャンバス操作性**：透明度保護、一時的な表示の左右反転（<kbd>Alt</kbd>+<kbd>F</kbd>）、定規＆ガイド（<kbd>Ctrl</kbd>+<kbd>R</kbd>）、`3×3`・水平・垂直のタイリングラップ描画と組み合わせられる **8方向 / 対角対称描画**。

### 8. ピクセルフィルター、ライブ FX＆実験的ペンメニュー

- **ピクセルフィルター**：リアルタイムキャンバスプレビュー付きのトーンカーブ（RGB + R/G/B チャンネル）、ポスタリゼーション、彩度低下（Rec.709 輝度）、デスペックル。
- **ライブ FX**：キャンバス/パレットスポイト付きの色の置換（<kbd>Shift</kbd>+<kbd>R</kbd>）、HSV カラー調整（<kbd>Ctrl</kbd>+<kbd>U</kbd>）、自動アウトライン生成（外側/内側、円形/正方形/ひし形接続）、3×3 畳み込みカーネル（ぼかし、シャープ、輪郭検出、エンボス）、ワンクリックの孤立ピクセルクリーンアップ。
- **ペンメニュー（実験的）**：ペンタブレット筆圧ダイナミクス（サイズ / 不透明度）、ブラシ手ぶれ補正スライダー＋数値入力、ブラシプリセットを独立したトップメニューに整理。

### 9. パレット管理、キャラクタースキン＆カラーランプ

- **25種類以上の内蔵パレット**：DawnBringer（DB8, DB16, DB32）、Windows 95、ゲームボーイ、PICO-8、C64、NES、Endesga 32、Solarized、Sweetie 16 など。
- **インポート＆エクスポート**：`.gpl`、`.pal`、`.hex`、Adobe Color Table（`.act`）、`.png` スウォッチに対応。
- **キャラクタースキン（パレットスワップ）＆カラーランプ**：名前付きスキン（デフォルト、ゴールド、シャドウ等）によるアトラス全体への即時リマップ、ディザリング付きパレットリマップ、2点間カラーランプの自動生成。

### 10. スマートアトラスパッキング、.aseprite 相互変換＆ゲームエンジン出力

- **スマートアトラスパッカー**：余白トリミング、2のべき乗（POT）サイズ化、境界ピクセル押し出し（テクスチャ滲み防止）、**空フレームのスキップ**、タグやスライス情報を正確に再マッピングしながらの**同一フレーム重複排除**。
- **バイナリ `.aseprite` / `.ase` インポート＆エクスポート**：レイヤー、グループ、リンクセル、描画モード、フレーム時間、タグ、スライス（8-bit インデックスカラー＆RGBA）を相互変換。
- **エンジン＆アセット出力**：純 Rust 製 **WebM 動画出力**（品質/スケール/FPS プリセット付き `.webm` VP8 エンコーダー）、Godot 4 `SpriteFrames`（`.tres`）、標準スプライトシート JSON、アニメーション `GIF`（背景破棄処理付き）、アニメーション `APNG`、Windows `.ico` / `.cur`（ピボットをホットスポットに設定可能）、PNG 連番 `.zip`、タグ・レイヤー・9スライスパーツごとの**一括エクスポート（.zip）**。
- **シートスライサー＆インタラクティブ 9スライス**：生のスプライトシートからフレーム境界を自動検出し、ワンクリック JSON 出力付きで伸縮可能な 9スライス UI をテスト。

### 11. クラシックな操作性、35種のテーマ、37言語＆クラッシュ復旧

- **コマンドパレット＆ショートカット設定**：コマンドパレットであらゆる機能を検索し、競合保護付きでショートカットを再設定。グループ化された1画面ショートカット一覧（<kbd>F1</kbd>）で全バインドを確認可能。
- **フォーカスモード＆マルチタブ**：<kbd>Tab</kbd> で全パネルを非表示にし、タブで複数プロジェクトを同時に編集。スタート画面や `ファイル → 最近使ったファイルを開く` から履歴へアクセス。
- **35種のテーマ＆37言語**：スタジオダーク/ライト、システムテーマ（ライトタイムライン自動同期）、CRT 端末、レトロゲーム機/PC テーマ（すべて WCAG AA コントラスト確認済み）と **37言語の完全ネイティブ UI 翻訳**。
- **自動保存＆履歴一覧**：クラッシュ復旧機能付きの45秒ノンブロッキングバックグラウンド自動保存、アトミックなコンパニオン書き込み、履歴一覧による元に戻す/やり直し。

### 12. タイルマップ＆タイルセットスタジオ

- **双方向レイヤー変換**：任意のピクセルレイヤーを `8×8`、`16×16`、`24×24`、`32×32` のタイルマップに変換し、完全な Undo 対応でピクセル（アクティブレイヤーまたは新規レイヤー）へベイクし戻せます。
- **リアルタイム同期の `タイル`＆`ピクセル` モード**：`タイルモード` では `水平反転`、`垂直反転`、`90°回転` を適用しながらタイルを配置・消去・スポイト取得でき、`ピクセルモード` で個別タイルのピクセルを描画するとマップ全体の全インスタンスが即座に更新されます。
- **タイルセット最適化＆出力**：**重複を統合**（反転/回転の対称一致も選択可能）で重複タイルを排除し、**未使用を削除**で不要タイルを整理。コンパクトな **Tilemap JSON** をコピーしたり、最適化された**タイルセットシート**を新規レイヤーへベイクしたりできます。

### 13. 内蔵デスクトップ MCP サーバー（40種の AI エージェントツール＆PNG ビジョン）

OniAnvil のデスクトップ版にはローカル **Model Context Protocol (MCP)** サーバー（`ヘルプ → MCP サーバー (AI エージェント)...`）が組み込まれており、AI コーディング／アートエージェント（Claude、Cursor、Antigravity および任意の MCP クライアント）が開いているスプライトプロジェクトを安全に検査・描画・アニメーション化・フィルター適用・書き出しできます。

- **ローカルファースト＆安全設計**：`127.0.0.1:7842/mcp` のみにバインド（Streamable HTTP + JSON-RPC 2.0、`GET /health`）、デフォルト無効、オプションの **Bearer トークン**認証、ライブ**最近のエージェント活動**監査ログ、ワンクリックの **MCP 設定 JSON コピー**ボタン、ウィンドウ非フォーカス時でも動作するバックグラウンドブリッジを備え、すべての変更系ツールを完全な **Undo/Redo** で保護します。

```json
{
  "mcpServers": {
    "onianvil": {
      "url": "http://127.0.0.1:7842/mcp"
    }
  }
}
```

| カテゴリ | 数 | 実装済み MCP ツール |
|:---|:---:|:---|
| **プロジェクト・ナビゲーション・履歴** | 8 | `new_project`, `get_project_info`, `select_frame`, `select_layer`, `set_fps`, `set_animation_tag`, `undo`, `redo` |
| **ビジョン＆ピクセル検査** | 3 | `render_frame_png` *（base64 PNG 画像コンテンツ）*, `render_spritesheet_png` *（base64 PNG アトラス）*, `get_frame_pixels` |
| **描画プリミティブ＆ピクセルグリッド** | 6 | `set_pixels`, `draw_pixel_grid` *（ASCII パレットドット絵）*, `draw_line`, `draw_rect`, `draw_ellipse`, `flood_fill` |
| **フレーム操作＆変形** | 7 | `add_frame`, `duplicate_frame`, `copy_frame`, `delete_frame`, `clear_frame`, `flip_frame`, `shift_frame` |
| **レイヤー＆ブレンド** | 6 | `add_layer`, `delete_layer`, `rename_layer`, `set_layer_props` *（表示、不透明度、描画モード、ロック）*, `move_layer`, `merge_layer_down` |
| **パレット** | 4 | `get_palette`, `set_palette`, `list_palettes`, `apply_builtin_palette` |
| **フィルター・プロシージャル FX・中割** | 3 | `apply_filter` *（outline, hsv, blur, sharpen, emboss, edge_detect, despeckle, posterize, desaturate, clean_stray）*, `run_proc_anim` *（hit_flash, auto_idle, afterimage, ground_shadow, colour_cycling）*, `generate_inbetween` |
| **ピボット・ソケット＆書き出し** | 3 | `set_pivot`, `set_action_point`, `export_asset` *（png, gif, apng, webm, aseprite, godot_tres, json）* |

---

## 操作方法＆キーボードショートカット

> [!NOTE]
> macOS では、以下の **<kbd>Ctrl</kbd>** の箇所で **<kbd>Command (⌘)</kbd>** を使用してください。

| ショートカット | ツール / 操作 | 説明 |
|:---|:---|:---|
| <kbd>B</kbd> | **鉛筆** | オプションのピクセルパーフェクトモード付き 1px 精密描画 |
| <kbd>E</kbd> | **消しゴム** | ピクセルを透明に消去 |
| <kbd>I</kbd> / <kbd>Alt</kbd> | **スポイト** | キャンバスピクセルまたはリファレンス下絵から色を抽出 |
| <kbd>G</kbd> | **塗りつぶし / グラデーション** | 塗りつぶしとディザグラデーションを切り替え |
| <kbd>L</kbd> | **直線** | ライブプレビューと Shift 角度スナップ付きの直線描画 |
| <kbd>C</kbd> | **曲線** | 3クリック式の2次ベジェ曲線ツール |
| <kbd>U</kbd> | **長方形** | 長方形・正方形の輪郭線/塗りつぶし |
| <kbd>O</kbd> | **楕円** | 楕円・正円の輪郭線/塗りつぶし |
| <kbd>D</kbd> | **ディザブラシ** | 市松模様ディザマトリクスパターンで描画 |
| <kbd>S</kbd> | **シェーディング** | パレットランプに沿った段階的な覆い焼き / 焼き込み |
| <kbd>Y</kbd> / <kbd>K</kbd> / <kbd>J</kbd> | **スプレー / 指先 / 散布** | テクスチャスプレー、乗算済み指先ぼかし、カスタムスタンプ散布 |
| <kbd>M</kbd> | **矩形選択** | マーチングアンツ付きの矩形領域選択 |
| <kbd>Q</kbd> | **なげなわ選択** | フリーハンド多角形選択 |
| <kbd>W</kbd> | **自動選択** | 隣接する同色領域を選択 |
| <kbd>P</kbd> | **ピボットポイント** | スプライト原点とアクションポイントを配置 |
| <kbd>Tab</kbd> / <kbd>Alt</kbd>+<kbd>F</kbd> | **フォーカスモード / 表示反転** | サイドパネルを非表示（<kbd>Tab</kbd>）またはキャンバス表示を左右反転（<kbd>Alt</kbd>+<kbd>F</kbd>） |
| <kbd>X</kbd> | **色の入れ替え** | 前景色と背景色を入れ替え |
| <kbd>[</kbd> / <kbd>]</kbd> | **ブラシサイズ** | ブラシサイズを縮小 / 拡大（`1..=32`） |
| <kbd>Ctrl</kbd> / <kbd>Command (⌘)</kbd> + <kbd>C</kbd> | **コピー** | 選択ピクセルをシステムクリップボードへコピー |
| <kbd>Ctrl</kbd> / <kbd>Command (⌘)</kbd> + <kbd>X</kbd> | **切り取り** | 選択ピクセルをシステムクリップボードへ切り取り |
| <kbd>Ctrl</kbd> / <kbd>Command (⌘)</kbd> + <kbd>V</kbd> | **貼り付け** | クリップボードのピクセルをアクティブフレームへ貼り付け |
| <kbd>Delete</kbd> / <kbd>Backspace</kbd> | **削除** | アクティブな選択範囲内のピクセルを消去 |
| <kbd>Ctrl</kbd> / <kbd>Command (⌘)</kbd> + <kbd>A</kbd> | **すべて選択** | アクティブフレーム内の全ピクセルを選択 |
| <kbd>Ctrl</kbd> / <kbd>Command (⌘)</kbd> + <kbd>D</kbd> / <kbd>Esc</kbd> | **選択解除** | アクティブな選択マスクを解除 |
| <kbd>Ctrl</kbd> / <kbd>Command (⌘)</kbd> + <kbd>Shift</kbd> + <kbd>I</kbd> | **選択範囲を反転** | アクティブな選択マスクを反転 |
| <kbd>Ctrl</kbd> / <kbd>Command (⌘)</kbd> + <kbd>Shift</kbd> + <kbd>D</kbd> | **フレームを複製** | タイムラインのアクティブフレームを複製 |
| <kbd>Ctrl</kbd> / <kbd>Command (⌘)</kbd> + <kbd>Alt</kbd> + <kbd>C</kbd> | **キャンバスサイズ** | 9グリッド基準キャンバスリサイズモーダルを開く |
| <kbd>Enter</kbd> / <kbd>Ctrl</kbd>+<kbd>Space</kbd> | **再生 / 一時停止** | タイムラインのアニメーション再生を切り替え |
| <kbd>Shift</kbd> + <kbd>R</kbd> | **色の置換** | ライブプレビュー付きの色置換モーダルを開く |
| <kbd>Ctrl</kbd> / <kbd>Command (⌘)</kbd> + <kbd>U</kbd> | **カラー調整** | HSV 色相 / 彩度 / コントラストモーダルを開く |
| <kbd>Ctrl</kbd> / <kbd>Command (⌘)</kbd> + <kbd>Shift</kbd> + <kbd>R</kbd> | **任意の角度で回転** | 任意角度回転モーダルを開く（RotSprite） |
| <kbd>Ctrl</kbd> / <kbd>Command (⌘)</kbd> + <kbd>Z</kbd> | **元に戻す** | 直前のキャンバス描画やツール操作を取り消し |
| <kbd>Ctrl</kbd> / <kbd>Command (⌘)</kbd> + <kbd>Y</kbd> / <kbd>Ctrl</kbd>/<kbd>Command (⌘)</kbd>+<kbd>Shift</kbd>+<kbd>Z</kbd> | **やり直し** | 取り消した操作をやり直し |
| <kbd>Space</kbd> + ドラッグ / 中ボタン | **キャンバス移動** | キャンバス座標上を滑らかに無限パン |
| <kbd>Ctrl</kbd> / <kbd>Command (⌘)</kbd> + ホイール / <kbd>+</kbd> / <kbd>-</kbd> | **ズーム** | マウスカーソル中心のピクセル鮮明な拡大・縮小 |
| <kbd>1</kbd> / <kbd>2</kbd> | **表示モード** | フレーム表示（<kbd>1</kbd>）とアトラス表示（<kbd>2</kbd>）を切り替え |
| <kbd>F</kbd> | **キャンバスを合わせる** | アクティブフレームをワークスペース中央へ自動フィット |
| <kbd>F1</kbd> | **ヘルプ** | キーボードショートカット一覧モーダルを開く |

---

## はじめに

### スタンドアロンバイナリ

ビルド済みの単体バイナリを **[GitHub Releases](https://github.com/rbm13s/OniAnvil/releases/latest)** からダウンロードするか、**[itch.io](https://rbm13s.itch.io/onianvil)** 経由でインストールしてください：

- **Windows**：`OniAnvil-1.5.0-windows-x86_64.zip` をダウンロードして展開し、`OniAnvil.exe` をダブルクリックします。
- **Linux**：`OniAnvil-1.5.0-linux-x86_64.tar.gz`（ポータブル版）をダウンロードするか、Debian/Ubuntu パッケージ `onianvil_1.5.0_amd64.deb` をインストールします：
  ```bash
  sudo dpkg -i onianvil_1.5.0_amd64.deb
  ```
- **macOS**：`OniAnvil-1.5.0-macos-universal.zip` をダウンロードして展開し、`OniAnvil.app` をアプリケーションフォルダへドラッグします。ユニバーサルバイナリのため Apple Silicon（M1/M2/M3/M4）と Intel Mac の両方でネイティブ動作します。
- **Web**：インストール不要でブラウザから直接起動できます：**[WebAssembly アプリを起動](https://rbm13s.github.io/OniAnvil/app/?lang=ja)**。
  > [!WARNING]
  > WebAssembly（ブラウザ）版は**実験的（Experimental）**ステータスです。ブラウザのサンドボックス制限、WebGL/WebGPU の差異、クリップボード制限により、ネイティブデスクトップ版と比較して軽微な描画の乱れやパフォーマンス低下が発生する場合があります。本格的な制作作業にはネイティブデスクトップ版を強く推奨します。

---

### ソースからのビルド

#### 必要環境
- **Rust ツールチェーン**：[rustup.rs](https://rustup.rs/) から Rust（1.88 以上推奨）をインストールします：
  ```bash
  curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
  ```
- **Linux ビルド依存パッケージ**（Debian/Ubuntu）：
  ```bash
  sudo apt-get update
  sudo apt-get install -y build-essential pkg-config libxcb-render0-dev libxcb-shape0-dev \
    libxcb-xfixes0-dev libxkbcommon-dev libxkbcommon-x11-dev libssl-dev libgtk-3-dev libgl1-mesa-dev
  ```

#### 1. ネイティブデスクトップ版のコンパイル＆実行
```bash
# リポジトリをクローン
git clone https://github.com/rbm13s/OniAnvil.git
cd OniAnvil

# テストスイートを実行
cargo test

# 最適化されたリリースバイナリをビルドして実行
cargo run --release
```

#### 2. WebAssembly 版のコンパイル（Trunk 経由）
```bash
# wasm32 ターゲットと Trunk ビルダーをインストール
rustup target add wasm32-unknown-unknown
cargo install --locked trunk

# ホットリロード対応のローカル開発サーバーを起動
trunk serve

# 最適化されたリリースファイルを docs/app/ へビルド
./build_wasm.sh        # Linux/macOS の場合
./build_wasm.ps1       # Windows PowerShell の場合
```

---

## ファイル形式＆コンパニオン構造

OniAnvil は独自のバイナリロックイン形式を避けています。すべてのプロジェクトは2つのクリーンでバージョン管理しやすいファイルで構成されます：

```
my_character/
├── my_character.png            # 標準的な PNG スプライトシートアトラス（任意のエンジンやビューアで開けます）
└── my_character.onianvil.json   # コンパニオン・メタデータサイドカー
```

`.onianvil.json` サイドカーには以下が保存されます：
- キャンバスグリッド設定：フレーム寸法、列数、フレーム数。
- レイヤー階層：トラック名、不透明度レベル、表示フラグ、ロック状態。
- アニメーションタグ：タグ名、開始/終了フレーム番号、再生方向（順再生、逆再生、ピンポン）、フレーム時間。
- パレット定義：アクティブなカラースウォッチ、名前付きスキンバリエーション、アクティブスキン番号。
- リファレンス下絵の状態：画像パス、スケール、パン位置、回転、不透明度、レイヤーモード。
- ピボットポイント：カスタムアクションポイント、武器アンカー、コリジョン中心。

---

## コントリビュート＆謝辞

コントリビュート、バグ報告、機能提案を歓迎します！
1. GitHub でリポジトリをフォークします。
2. 機能ブランチを作成します：`git checkout -b feature/my-new-feature`。
3. 変更をコミットします：`git commit -am 'Add new pixel tool'`。
4. ブランチへプッシュします：`git push origin feature/my-new-feature`。
5. Pull Request を作成します。

### 謝辞
- 初期デモ用スプライト **"Cat 2D Pixel Art"** は **xzany** 氏によって制作されました（[itch.io プロジェクトページ](https://xzany.itch.io/cat-2d-pixel-art)）。
- 素晴らしい **[egui](https://github.com/emilk/egui)** GUI ライブラリおよび **[wgpu](https://wgpu.rs/)** グラフィックスエコシステムを用いて構築されています。
- UI アイコンは @fontawesome による **[Font Awesome Free](https://fontawesome.com)** を使用しています（アイコン：CC BY 4.0、フォント：SIL OFL 1.1、コード：MIT ライセンス）。
- 収録レトロパレットには **DawnBringer**（Richard Fhager）氏制作の **DB8**、**DB16**、**DB32**（[DawnBringer Palettes](https://github.com/geoffb/dawnbringer-palettes)）およびクラシックな **Windows 95 (256)** パレットが含まれます。

---

## ライセンス＆免責事項

本プロジェクトは **[MIT ライセンス](../LICENSE)** の下で公開されています。商用・個人を問わず、ゲーム開発パイプラインで自由に利用・改変・配布・統合できます。

### 無保証および責任制限に関する免責事項
> [!IMPORTANT]
> **OniAnvil** は明示または黙示を問わず、いかなる保証や条件も伴わず、**「現状のまま（AS IS）」**かつ**「提供可能な範囲で（AS AVAILABLE）」****無償**で配布されます。
> 
> いかなる場合においても、著者、著作権者、または貢献者は、本ソフトウェアの使用または使用不能から生じるいかなる直接的、間接的、付随的、特別、懲罰的、または結果的損害（データの喪失、ファイルの破損、ハードウェアの故障、逸失利益、事業の中断を含むがこれらに限定されない）について、たとえそのような損害の可能性について知らされていたとしても、一切の責任を負いません。本プログラムの使用に関するすべての責任とリスクは、利用者自身が負うものとします。
