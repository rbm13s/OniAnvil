<div align="center">

<img src="assets/icon_256x256.jpg" alt="OniAnvil 로고" width="128" height="128" style="border-radius: 24px;" />

# OniAnvil

**게임 레디 아틀라스를 중심으로 구축된 픽셀 스프라이트 & 어니언 스킨 애니메이션 스튜디오**

[![Build & Release](https://github.com/rbm13s/OniAnvil/actions/workflows/build.yml/badge.svg)](https://github.com/rbm13s/OniAnvil/actions/workflows/build.yml)
[![Downloads](https://img.shields.io/github/downloads/rbm13s/OniAnvil/total?logo=github&color=blue)](https://github.com/rbm13s/OniAnvil/releases)
[![Rust](https://img.shields.io/badge/Rust-2021_Edition-orange?logo=rust)](https://www.rust-lang.org/)
[![GUI](https://img.shields.io/badge/GUI-egui_%2F_eframe_0.37-blue)](https://github.com/emilk/egui)
[![Renderer](https://img.shields.io/badge/Renderer-wgpu-green)](https://wgpu.rs/)
[![Languages](https://img.shields.io/badge/Languages-37_Locales-purple)](#11-클래식한-인체공학-35가지-테마-37개-언어-및-충돌-복구)
[![Platform](https://img.shields.io/badge/Platform-Windows_%7C_Linux_%7C_macOS_%7C_Web-0078D6)](#시작하기)
[![Web Demo](https://img.shields.io/badge/Online_App-Try_in_Browser_(Experimental)-yellow?logo=webassembly)](https://rbm13s.github.io/OniAnvil/app/?lang=ko)
[![License: MIT](https://img.shields.io/badge/License-MIT-yellow.svg)](../LICENSE)

<br/>

👉 **[🚀 브라우저에서 OniAnvil 체험하기 (WebAssembly)](https://rbm13s.github.io/OniAnvil/app/?lang=ko)** *(⚠️ 실험적 빌드: WebGL/WASM 제한 및 버그가 있을 수 있습니다)* • **[🌐 공식 문서 웹사이트](https://rbm13s.github.io/OniAnvil/ko.html)**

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
[日本語](README-ja.md) •
**한국어**

</div>

---

## 목차

- [소개](#소개)
- [핵심 기능 한눈에 보기](#핵심-기능-한눈에-보기)
- [스크린샷 및 비주얼 투어](#스크린샷-및-비주얼-투어)
- [전체 도구 레퍼런스 (18개 도구)](#전체-도구-레퍼런스-18개-도구)
- [기능 문서](#기능-문서)
  - [1. 아틀라스 우선 아키텍처 및 종속성 없는 저장](#1-아틀라스-우선-아키텍처-및-종속성-없는-저장)
  - [2. 레이어 그룹, 16가지 블렌드 모드, 클리핑 마스크 및 타임라인](#2-레이어-그룹-16가지-블렌드-모드-클리핑-마스크-및-타임라인)
  - [3. 실시간 애니메이션 미리보기 및 전체 화면 모드](#3-실시간-애니메이션-미리보기-및-전체-화면-모드)
  - [4. 어니언 스킨 및 중간 프레임 보간](#4-어니언-스킨-및-중간-프레임-보간)
  - [5. 참조 밑그림 및 스케치를 스프라이트로 굽기](#5-참조-밑그림-및-스케치를-스프라이트로-굽기)
  - [6. 절차적 VFX 및 애니메이션 생성기](#6-절차적-vfx-및-애니메이션-생성기)
  - [7. 정밀 선택, RotSprite 및 Scale2x](#7-정밀-선택-rotsprite-및-scale2x)
  - [8. 픽셀 필터, 라이브 FX 및 실험적 펜 메뉴](#8-픽셀-필터-라이브-fx-및-실험적-펜-메뉴)
  - [9. 팔레트 관리, 캐릭터 스킨 및 컬러 램프](#9-팔레트-관리-캐릭터-스킨-및-컬러-램프)
  - [10. 스마트 아틀라스 패킹, .aseprite 왕복 변환 및 게임 엔진 내보내기](#10-스마트-아틀라스-패킹-aseprite-왕복-변환-및-게임-엔진-내보내기)
  - [11. 클래식한 인체공학, 35가지 테마, 37개 언어 및 충돌 복구](#11-클래식한-인체공학-35가지-테마-37개-언어-및-충돌-복구)
  - [12. 타일맵 및 타일셋 스튜디오](#12-타일맵-및-타일셋-스튜디오)
  - [13. 내장 데스크톱 MCP 서버 (40개 AI 에이전트 도구 및 PNG 비전)](#13-내장-데스크톱-mcp-서버-40개-ai-에이전트-도구-및-png-비전)
- [조작 및 키보드 단축키](#조작-및-키보드-단축키)
- [시작하기](#시작하기)
  - [독립 실행형 바이너리](#독립-실행형-바이너리)
  - [소스에서 빌드하기](#소스에서-빌드하기)
- [파일 형식 및 컴패니언 아키텍처](#파일-형식-및-컴패니언-아키텍처)
- [기여 및 감사의 말](#기여-및-감사의-말)
- [라이선스](#라이선스-및-면책-조항)

---

## 소개

**OniAnvil**(*'**Oni**on-Skinning + **Anvil** Sprite Forge'에서 유래*)은 Rust로 작성된 빠르고 오픈 소스인 픽셀 아트 및 스프라이트 애니메이션 스튜디오입니다. Windows, Linux, macOS Universal에서 하드웨어 가속(`wgpu`)으로 네이티브 실행되며, WebAssembly(`glow`)를 통해 최신 브라우저에서도 설치 없이 바로 실행할 수 있습니다.

대부분의 스프라이트 에디터는 애니메이션을 게임 엔진에 넣기 전에 병합하고, 자르고, 다시 패킹해야 하는 고립된 레이어로 취급합니다. **OniAnvil은 아틀라스 우선(Atlas-First) 방식으로 작동합니다:** 스프라이트 시트 텍스처(`atlas_rgba`)가 단일 진실 공급원입니다. 프레임, 레이어 그룹, 블렌드 모드, 애니메이션 태그, 9-슬라이스 여백, 게임플레이 소켓이 항상 아틀라스와 동기화됩니다.

## 핵심 기능 한눈에 보기

- **클래식하고 집중력 있는 인터페이스**: 익숙한 작업 공간 레이아웃(왼쪽에 아이콘 중심 18개 도구, 중앙 캔버스, 오른쪽 실시간 미리보기 및 팔레트, 하단 멀티 트랙 타임라인), <kbd>Tab</kbd> 집중 모드, 검색 가능한 **명령 팔레트**, 충돌 감지 기능이 있는 전체 단축키 재설정.
- **빠르고 가벼우며 어디서나 실행**: 즉각적인 네이티브 Rust 시작, 증분 픽셀 퍼펙트(Pixel-Perfect) 렌더링, **Windows / Linux(`.tar.gz` & `.deb`) / macOS Universal / 브라우저(WASM)** 지원, **37개 네이티브 언어** 및 **35가지 WCAG AA 검증 테마**.
- **어니언 스킨 및 중간 프레임 보간**: 다중 프레임 고스트 표시(이전/다음 프레임 색상 틴트, 불투명도 감쇠, 루프 래핑)와 함께 **4가지 프레임 보간 모드**(*픽셀 플로우*, *일관된 모션*, *디더링 모프*, *크로스 디졸브*) 제공.
- **참조 밑그림 및 유연한 스케치 래스터라이저**: PNG/JPEG/WebP 참조 이미지를 밑그림으로 따라 그리거나(`1:1 픽셀`, 배율, 회전, 불투명도), **7가지 샘플링 모드**, **10가지 디더링 알고리즘**, 크로마키 배경 제거를 사용해 컨셉/AI 아트를 선명한 픽셀 스프라이트로 직접 변환할 수 있습니다.
- **절차적 VFX, 2.5D 라이팅 및 물리 생성기**: 액션 포인트 추적을 지원하는 매끄러운 루프 **불꽃 / VFX 생성기**, **천 물리 FX(Cloth Physics FX)**, **2.5D 라이트 및 텍스처 엔진**(직접 그릴 수 있는 깊이/발광/기울기 맵과 팔레트에 스냅되는 최대 4개의 컬러 조명), **스프라이트 충돌 물리 파티클**, **스타일 픽셀 텍스트**, **베기 궤적(Slash Arc)**, *히트 플래시*, *잔상*, *자동 대기(Auto-Idle)*, *컬러 사이클링*, *지면 그림자*, 실시간 미리보기 지원 **래핑 오프셋(Offset Canvas with Wrap)**.
- **타일맵 및 타일셋 스튜디오**: 픽셀 레이어와 타일맵 간 양방향 변환, `타일` / `픽셀` 모드 전환(타일 픽셀 편집 시 맵 전체의 모든 인스턴스가 즉시 동기화), 타일 브러시 반전/회전(`수평`/`수직`/`90°`), 타일 중복 제거(대칭 일치 지원 `중복 병합`, `미사용 타일 제거`), 타일셋 시트 또는 JSON 내보내기 지원.
- **프로 레이어 스택, `.aseprite` 왕복 변환 및 WebM 내보내기**: 중첩 **레이어 그룹**, **16가지 블렌드 모드**, **클리핑 마스크**, 프레임별 **셀 불투명도**, 바이너리 `.aseprite` / `.ase` **가져오기 및 내보내기**, 순수 Rust **WebM 비디오 내보내기**, 스마트 아틀라스 중복 제거, Godot `.tres`, `APNG`, `GIF`, `.ico`/`.cur`, 일괄 `.zip` 내보내기 지원.
- **내장 데스크톱 MCP 서버 (40개 AI 도구)**: 로컬 `127.0.0.1:7842/mcp` Model Context Protocol 서버가 **40개 도구**, **PNG 비전**, 백그라운드 브리지, 선택적 Bearer 토큰 인증, 완전한 Undo/Redo를 제공하여 AI 에이전트(Claude, Cursor, Antigravity)가 안전하게 스프라이트를 검사·드로잉·애니메이션·내보내기할 수 있습니다.
- **내장된 안전성**: 충돌 복구 기능이 포함된 논블로킹 **45초 백그라운드 자동 저장**, 원자적 `.png` + `.onianvil.json` 저장, 멀티 탭 문서, **작업 내역(Visual History)** 실행 취소/다시 실행.

---

## 스크린샷 및 비주얼 투어

> 🎬 **온라인 비디오 데모 감상하기:** 8가지 워크플로우, 도구 및 생성기 데모의 대화형 HTML5 플레이어를 **[rbm13s.github.io/OniAnvil/ko.html#videos](https://rbm13s.github.io/OniAnvil/ko.html#videos)**(또는 [`video/`](video) 폴더)에서 확인하세요:
> [워크플로우 및 어니언 스킨](https://rbm13s.github.io/OniAnvil/video/demo_workflow.mp4) • [스케치를 스프라이트로 굽기](https://rbm13s.github.io/OniAnvil/video/demo_bake_sketch.mp4) • [중간 프레임 생성](https://rbm13s.github.io/OniAnvil/video/demo_inbetween.mp4) • [불꽃 VFX](https://rbm13s.github.io/OniAnvil/video/demo_vfx_generate_fire.mp4) • [베기 궤적](https://rbm13s.github.io/OniAnvil/video/demo_vfx_generate_arc.mp4) • [절차적 애니메이션](https://rbm13s.github.io/OniAnvil/video/demo_vfx_generate_procedural.mp4) • [3×3 타일 및 대칭](https://rbm13s.github.io/OniAnvil/video/demo_tiled_symmetry.mp4) • [베지어 곡선](https://rbm13s.github.io/OniAnvil/video/demo_curve.mp4)

<div align="center">

### 1. 메인 캔버스 및 스튜디오 작업 공간
*하드웨어 가속 뷰포트, 멀티 트랙 타임라인, 실시간 미리보기, 팔레트 견본 및 정밀 도구 모음을 갖춘 고성능 픽셀 작업 공간.*

<p align="center">
  <img src="screenshots/main.png" alt="OniAnvil 메인 작업 공간 다크 테마" width="950" /><br/><br/>
<img src="screenshots/main_light.png" alt="OniAnvil 메인 작업 공간 라이트 테마" width="950" />
</p>

<br/><br/>

### 2. 멀티 트랙 애니메이션 타임라인
*스택형 레이어 트랙(`V1, V2...`), 연결된 프레임 셀 인스턴스(`🔗`), 유지 시간 배율, 색상으로 구분된 애니메이션 태그를 갖춘 비선형 멀티 트랙 타임라인.*

<p align="center">
  <img src="screenshots/timeline.png" alt="OniAnvil 멀티 트랙 타임라인" width="950" />
</p>

<br/><br/>

### 3. 정밀 도구 및 액션 툴바
*아이콘 중심의 1열 및 2열 도킹 모드(`34×28` 아이콘 버튼 및 툴팁)를 지원하는 18개 드로잉 도구 모음과 브러시 크기, 픽셀 퍼펙트, 알파 잠금, 대칭(가로, 세로, 4분면, 대각선, 8×) 및 보기 전환용 깔끔한 컨텍스트 툴바.*
<p align="center">
  <img src="screenshots/toolbar.png" alt="OniAnvil 액션 툴바" width="750" /><br/><br/>
  <img src="screenshots/tools.png" alt="OniAnvil 2열 도구 패널" />
</p>

<br/><br/>

### 4. 실시간 애니메이션 및 전체 화면 미리보기
*태그 필터링, 역재생/핑퐁 모드, 가변 FPS, 확대/스크롤 제어를 지원하는 전용 실시간 재생 도크 및 클리핑된 전체 화면 스프라이트 미리보기 모달(`맞춤` / 배율).*
<p align="center">
  <img src="screenshots/live_preview.png" alt="OniAnvil 실시간 미리보기" />
  &nbsp;&nbsp;
  <img src="screenshots/live_preview_scroll_test.png" alt="OniAnvil 실시간 미리보기 확대" />
  &nbsp;&nbsp;
  <img src="screenshots/fullscreen_preview.png" alt="전체 화면 스프라이트 미리보기" />
</p>

<br/><br/>

### 5. 팔레트 관리, 스왑 및 컬러 램프
*전경/배경 색상 견본 상자, 자동 2점 컬러 램프 생성 및 이름 지정 팔레트 스킨 교체를 갖춘 포괄적인 컬러 엔진.*

<p align="center">
  <img src="screenshots/palette_and_swaps.png" alt="OniAnvil 팔레트 및 스킨 교체" />
</p>

<br/><br/>

### 6. 참조 스케치 트레이싱 및 고급 "스케치를 스프라이트로 굽기"
*변환 제어, 팔레트 스냅이 적용된 스마트 색상 샘플링, 다중 프레임 어니언 스킨 고스트와 함께 컨셉 스케치나 사진을 밑그림/오버레이로 불러옵니다.*

<p align="center">
  <img src="screenshots/sketch_and_onion_skin.png" alt="OniAnvil 스케치 및 어니언 스킨" />
</p>

<br/>

#### 스케치를 스프라이트로 굽기 (컨셉 및 AI 아트 래스터라이저)
*7가지 정밀 샘플링 알고리즘(우세 색상, 중앙값, 대비 우선, 최대 채도, 가우시안, 영역 평균, 중심점), 외곽선 경계 보호 기능이 포함된 10가지 디더링 모드(Bayer 2×2/4×4/8×8, Floyd-Steinberg, Atkinson, Burkes, Sierra Lite, Stucki, 블루 노이즈, 스캔라인), 크로마키 배경 제거(픽셀화된 스프라이트 및 원본 스케치 샘플링 모두 지원)를 사용하여 참조 스케치와 AI 아트를 선명한 픽셀 스프라이트로 즉시 변환합니다.*

<p align="center">
  <img src="screenshots/Bake_sketch_to_sprite_1.png" alt="스케치를 스프라이트로 굽기 모달" />
  &nbsp;&nbsp;&nbsp;&nbsp;
  <img src="screenshots/Bake_sketch_to_sprite_2.png" alt="스케치 굽기 실시간 미리보기" />
</p>

<p align="center">
  <img src="screenshots/Bake_sketch_to_sprite_sampling.png" alt="샘플링 모드" />
  &nbsp;&nbsp;
  <img src="screenshots/Bake_sketch_to_sprite_dithering.png" alt="10가지 디더링 모드" />
  &nbsp;&nbsp;
  <img src="screenshots/Bake_sketch_to_sprite_background_removal_and_clolor_tuning.png" alt="배경 제거 및 색상 튜닝" />
</p>

<br/><br/>

### 7. 피벗 포인트 및 충돌 액션 포인트
*대화형 캔버스 기즈모로 스프라이트 기준 원점과 사용자 지정 이름의 게임플레이 포인트(무기 앵커, 발사체 방출기, 머리, 발자국)를 정의합니다.*

<p align="center">
  <img src="screenshots/pivot_and_action_points.png" alt="OniAnvil 피벗 및 액션 포인트" />
</p>

<br/><br/>

### 8. 스프라이트 시트 슬라이서, 9-그리드 스케일러 및 대화형 9-슬라이스 미리보기
*자동 스프라이트 경계 검출 슬라이싱, 9-슬라이스 UI 여백 설정 및 원클릭 JSON 복사 기능이 있는 대화형 9-슬라이스 크기 조정 미리보기.*
<p align="center">
  <img src="screenshots/slicer.png" alt="OniAnvil 시트 슬라이서" />
  &nbsp;&nbsp;
  <img src="screenshots/3x3.png" alt="OniAnvil 9-슬라이스 크기 조절기" />
  &nbsp;&nbsp;
  <img src="screenshots/nine_slice_preview.png" alt="대화형 9-슬라이스 미리보기" />
</p>

<br/><br/>

### 9. 실시간 이미지 FX 및 픽셀 필터 (실시간 미리보기 지원)
*모든 효과 대화 상자는 실시간 캔버스 미리보기, 대화형 스포이트, 곡선/포스터리제이션/채도 감소/잡티 제거 픽셀 필터 및 비파괴 취소를 지원합니다.*
<p align="center">
  <img src="screenshots/pixel_filters.png" alt="픽셀 필터" />
  &nbsp;&nbsp;&nbsp;&nbsp;
  <img src="screenshots/outline_generator.png" alt="외곽선 생성기" />
</p>
<p align="center">
  <img src="screenshots/replace_color.png" alt="색상 바꾸기" />
  &nbsp;&nbsp;&nbsp;&nbsp;
  <img src="screenshots/hue_saturation_contrast.png" alt="색조 채도 대비" />
</p>
<p align="center">
  <img src="screenshots/matrix_filter.png" alt="행렬 필터" />
  &nbsp;&nbsp;&nbsp;&nbsp;
  <img src="screenshots/remap_to_palette.png" alt="팔레트에 다시 매핑" />
</p>

<br/><br/>

### 10. 절차적 VFX 및 애니메이션 생성기
*액션 포인트 추적 기능이 있는 매끄러운 루프 불꽃/연기/플라즈마, 히트 플래시 / 잔상 / 자동 대기 / 컬러 사이클링 / 지면 그림자, 베기 궤적 및 실시간 미리보기 지원 래핑 오프셋.*
<p align="center">
  <img src="screenshots/fire_generator.png" alt="불꽃 / VFX 생성기" />
  &nbsp;&nbsp;&nbsp;&nbsp;
  <img src="screenshots/proc_anim.png" alt="절차적 애니메이션 생성기" />
</p>
<p align="center">
  <img src="screenshots/slash_arc.png" alt="베기 궤적 생성기" />
  &nbsp;&nbsp;&nbsp;&nbsp;
  <img src="screenshots/offset_wrap.png" alt="래핑 오프셋" />
</p>

<br/><br/>

### 11. 캔버스 격자 및 배경 모드
*픽셀 격자, 타일 격자, 어두운 체크무늬, 밝은 체크무늬 및 사용자 지정 단색 배경 간을 매끄럽게 전환하세요.*
<p align="center">
  <img src="screenshots/grid_and_dark_checkerboard.png" alt="격자와 어두운 체크무늬" />
  &nbsp;&nbsp;
  <img src="screenshots/no_grid_light_checkerboard.png" alt="밝은 체크무늬" />
  &nbsp;&nbsp;
  <img src="screenshots/custom_solid_background.png" alt="사용자 지정 단색 배경" />
</p>

<br/><br/>

### 12. 새 프로젝트 생성 마법사
*프로젝트 시작 시 캔버스 크기, 프레임 수, 열 격자 레이아웃을 구성하고 20가지 이상의 정통 레트로 팔레트 중에서 선택하세요.*
<p align="center">
  <img src="screenshots/new_project.png" alt="새 프로젝트 마법사" />
  &nbsp;&nbsp;&nbsp;&nbsp;
  <img src="screenshots/new_project_palettes.png" alt="새 프로젝트 팔레트" />
</p>

<br/><br/>

### 13. 35가지 정통 레트로 및 모던 테마
*DaisyUI 스타일 시각적 색상 점 견본, 컴팩트한 스크롤 가능 드롭다운, 스튜디오 다크/라이트, CRT 호박색/녹색/시안 형광체, 클래식 콘솔(PlayStation 1, Game Boy, SNES, Dreamcast, Genesis) 및 디자이너 테마를 포함합니다.*
<p align="center">
  <img src="screenshots/themes.png" alt="테마 메뉴" />
  &nbsp;&nbsp;
  <img src="screenshots/crt_orange_theme.png" alt="CRT 호박색 테마" />
  &nbsp;&nbsp;
  <img src="screenshots/psx_theme.png" alt="PSX 테마" />
</p>

<br/><br/>

### 14. 메뉴 시스템, 명령 팔레트 및 사용자 지정 단축키
*아이콘이 정렬된 컴팩트한 상단 메뉴(`파일`, `편집`, `선택`, `필터`, `펜`, `생성`, `보기`, `언어`, `도움말`), 검색 가능한 명령 팔레트, 충돌 방지 기능이 있는 전체 단축키 사용자 지정, 그룹화된 단일 화면 단축키 치트 시트.*
<p align="center">
  <img src="screenshots/file_menu.png" alt="파일 메뉴" />
  <img src="screenshots/edit_menu.png" alt="편집 메뉴" />
  <img src="screenshots/select_menu.png" alt="선택 메뉴" />
  <img src="screenshots/filters_menu.png" alt="필터 메뉴" />
  <img src="screenshots/pen_menu.png" alt="펜 메뉴 (실험적)" />
  <img src="screenshots/generate_menu.png" alt="생성 메뉴" />
  <img src="screenshots/view_menu.png" alt="보기 메뉴" />
</p>
<p align="center">
  <img src="screenshots/command_palette.png" alt="명령 팔레트" />
  &nbsp;&nbsp;&nbsp;&nbsp;
  <img src="screenshots/configure_hotkeys.png" alt="단축키 설정" />
</p>
<p align="center">
  <img src="screenshots/help.png" alt="키보드 단축키 도움말 모달" />
</p>

<br/><br/>

### 15. 9-그리드 캔버스 크기 조정 (앵커 고정)
*픽셀 내용을 임의의 사분면이나 중앙에 고정하여 캔버스 크기를 확장하거나 자를 수 있는 대화형 9점 방향 앵커 격자(<kbd>Ctrl</kbd> + <kbd>Alt</kbd> + <kbd>C</kbd>).*
<p align="center">
  <img src="screenshots/canvas_size.png" alt="9-그리드 캔버스 크기 조정 모달" />
</p>

<br/><br/>

### 16. 애니메이션 중간 프레임 보간 및 모션 합성
*실시간 재생 미리보기와 함께 4가지 특수 모션 알고리즘(픽셀 플로우 벡터 변위, 일관된 모션 클러스터 추적, 디더링 모프, 크로스 디졸브)을 사용하여 중간 프레임을 합성합니다.*
<p align="center">
  <img src="screenshots/Generate_Inbetween_Frames_experimental.png" alt="중간 프레임 생성기 모달" />
</p>

</div>

---

## 전체 도구 레퍼런스 (18개 도구)

OniAnvil에는 18개의 정밀 드로잉, 브러시, 도형, 선택 및 메타데이터 도구가 포함되어 있습니다. 아이콘은 오픈 소스 **Font Awesome Free** 아이콘 모음을 사용하여 렌더링됩니다 *(아이콘: CC BY 4.0, 글꼴: SIL OFL 1.1)*.

| 도구 | 아이콘 | 단축키 | 브러시 크기 | 픽셀 퍼펙트 | 설명 |
|:---|:---:|:---:|:---:|:---:|:---|
| **연필** | ✏️ | <kbd>B</kbd> | 1..32 px | 예 | 증분 **픽셀 퍼펙트** 모서리 정리, 사용자 지정 선택 스탬프 브러시(<kbd>Ctrl</kbd>/<kbd>Cmd</kbd>+<kbd>B</kbd>) 및 스탬프 회전을 지원하는 기본 드로잉 도구. |
| **지우개** | 🧹 | <kbd>E</kbd> | 1..32 px | 예 | 픽셀을 투명(` [0, 0, 0, 0]`)으로 지우며, 1px에서 픽셀 퍼펙트 및 우클릭 색상 교체를 지원합니다. |
| **스포이트** | 💉 | <kbd>I</kbd> / <kbd>Alt</kbd> | 1 px | 아니오 | 좌클릭으로 주 색상(전경), 우클릭으로 보조 색상(배경)을 캔버스, 레이어 또는 참조 스케치에서 추출합니다. |
| **페인트통** | 🪣 | <kbd>G</kbd> | 해당 없음 | 아니오 | 설정 가능한 색상 허용 오차(`0..=255`) 및 선택 영역 제한이 있는 큐 기반 BFS 채우기. |
| **그라디언트** | 🌈 | <kbd>G</kbd> *(전환)* | 해당 없음 | 아니오 | 프리셋 및 Bayer/디더링 옵션을 지원하는 전경색과 배경색 간의 선형, 방사형, 각도 그라디언트. |
| **직선** | 📏 | <kbd>L</kbd> | 1..16 px | 아니오 | 실시간 드래그 미리보기 및 <kbd>Shift</kbd> 45°/90° 축 고정을 지원하는 브레젠험 직선 도구. |
| **곡선** | 〰️ | <kbd>C</kbd> | 1..16 px | 예 | 3클릭 2차 베지어 곡선(1px에서 픽셀 퍼펙트 지원). |
| **직사각형** | ⬜ | <kbd>U</kbd> | 1..16 px | 아니오 | 외곽선 또는 채워진 직사각형. <kbd>Shift</kbd>를 누르면 1:1 정사각형이 됩니다. |
| **타원** | ⭕ | <kbd>O</kbd> | 1..16 px | 아니오 | 중점 타원 및 원형. <kbd>Shift</kbd>를 누르면 완벽한 원형이 됩니다. |
| **디더링 브러시** | 🏁 | <kbd>D</kbd> | 1..32 px | 아니오 | 전경색과 배경색이 번갈아 나타나는 체크무늬 디더링 패턴으로 그립니다. |
| **셰이딩 도구** | 🌓 | <kbd>S</kbd> | 1..32 px | 아니오 | 활성 팔레트 컬러 램프를 따라 증분식 닷지(밝게) 및 번(어둡게) 음영을 적용합니다. |
| **스프레이** | 💨 | <kbd>Y</kbd> | 1..32 px | 아니오 | 밀도/반경 조절 및 바둑판식 래핑을 지원하는 무작위 픽셀 스프레이. |
| **문지르기** | 👆 | <kbd>K</kbd> | 1..32 px | 아니오 | 어두운 테두리 후광 없이 색상을 부드럽게 섞는 사전 곱셈 알파 안전 픽셀 문지르기. |
| **흩뿌리기** | ✨ | <kbd>J</kbd> | 1..32 px | 아니오 | 브러시 점이나 캡처한 사용자 지정 스탬프를 지터와 회전을 주어 획을 따라 흩뿌립니다. |
| **사각 선택** | ⬚ | <kbd>M</kbd> | 해당 없음 | 아니오 | 움직이는 점선 경계, 추가/빼기/교차 수정자 및 드래그 이동을 지원하는 사각형 선택 영역. |
| **올가미 선택** | ➰ | <kbd>Q</kbd> | 해당 없음 | 아니오 | 자체 교차 루프에서도 프레임에 클리핑된 스캔라인 0이 아닌 감기 규칙 채우기를 지원하는 자유 다각형 올가미. |
| **마술봉** | 🪄 | <kbd>W</kbd> | 해당 없음 | 아니오 | 조절 가능한 RGB 허용 오차 내에서 연속되거나 전체적으로 일치하는 색상 선택. |
| **피벗 및 액션** | 🎯 | <kbd>P</kbd> | 해당 없음 | 아니오 | 스프라이트 원점(`0..=fw`, `0..=fh`) 및 이름 지정 게임플레이 액션 포인트(`weapon`, `head`, `emitter` 등)의 대화형 배치. |

---

## 기능 문서

### 1. 아틀라스 우선 아키텍처 및 종속성 없는 저장

OniAnvil에서 마스터 텍스처 아틀라스(`atlas_rgba`)는 게임 엔진이 불러오는 실제 스프라이트 시트 텍스처를 그대로 나타냅니다:
- **단일 프레임 모드(`1`)**: 하나의 활성 애니메이션 프레임에 집중하여 편집하면서 아틀라스의 해당 셀을 즉시 업데이트합니다.
- **아틀라스 모드(`2`)**: 전체 스프라이트 시트 격자를 표시하여 거시적인 정렬 확인과 일괄 편집을 수행합니다.
- **이중 컴패니언 저장**: 프로젝트는 표준 무손실 `.png` 스프라이트 시트와 함께 레이어 그룹, 블렌드 모드, 태그, 유지 시간 배율, 피벗, 9-슬라이스 여백, 팔레트 스킨을 저장하는 가벼운 `.onianvil.json` 사이드카 파일로 저장됩니다.
- **9-그리드 캔버스 크기 조정, 격자 재배치 및 자동 잘라내기**: 9개 사분면 중 하나에 고정하여 캔버스 크기를 확장하거나 자르고(<kbd>Ctrl</kbd>+<kbd>Alt</kbd>+<kbd>C</kbd>), `편집` 메뉴에서 격자 크기를 다시 자르거나 빈 여백을 자동으로 정리할 수 있습니다.

### 2. 레이어 그룹, 16가지 블렌드 모드, 클리핑 마스크 및 타임라인

하단 타임라인은 NLE 스타일 프레임 트랙과 전문가용 합성 제어를 결합합니다:
- **레이어 그룹 및 계층 구조**: 들여쓰기/내어쓰기 컨트롤을 사용하여 접을 수 있는 폴더로 레이어를 정리합니다.
- **16가지 블렌드 모드, 클리핑 마스크 및 셀 불투명도**: 일반, 곱하기, 스크린, 오버레이, 어둡게, 밝게, 색상 닷지, 색상 번, 하드 라이트, 소프트 라이트, 차이, 제외, 색조, 채도, 색상, 광도로 합성하고, 아래 레이어에 클리핑하며, 트랙을 복제하지 않고 프레임별 셀 불투명도를 조절할 수 있습니다.
- **트랙 및 프레임 제어**: 표시 여부, 편집 잠금, 아래로 병합, 유지 시간 배율(`2×`, `3×`), 연결된 프레임 셀(`🔗`), 색상 구분 애니메이션 태그(`idle`, `walk`, `attack`), 정방향 / 역방향 / 핑퐁 재생(`1..=120` FPS).

### 3. 실시간 애니메이션 미리보기 및 전체 화면 모드

- **실시간 미리보기 도크**: 캔버스 확대/이동과 독립적으로 애니메이션을 재생하며, 태그 필터링, 가변 속도, 확대/스크롤 제어 및 동기화된 뷰포트 배경(어두운/밝은 체크무늬, 사용자 지정 단색 또는 마젠타 `#FF00FF`)을 지원합니다.
- **전체 화면 스프라이트 미리보기**: `화면에 맞추기` / 배율 조정으로 실루엣과 애니메이션 타이밍을 방해 없이 점검할 수 있는 전용 전체 화면 모달.

### 4. 어니언 스킨 및 중간 프레임 보간

- **고급 어니언 스킨**: 이전/다음 프레임 독립 틴트, 설정 가능한 불투명도 감쇠 곡선, 1번 프레임과 마지막 프레임 간 루프 래핑, <kbd>Space</kbd> 빠른 엿보기.
- **중간 프레임 보간 (실험적)**: 두 키 포즈 사이에 **4가지 모션 알고리즘**을 사용하여 중간 프레임을 합성합니다:
  - **픽셀 플로우** (벡터 변위 궤적),
  - **일관된 모션** (단단한 실루엣을 유지하는 강체 클러스터 추적),
  - **디더링 모프** (정렬된 Bayer 전환),
  - **크로스 디졸브** (부드러운 알파 블렌딩),
  양방향 / 정방향 / 역방향 흐름 모드, 활성 레이어 또는 전체 레이어 범위, 대화형 재생 미리보기 지원.

### 5. 참조 밑그림 및 스케치를 스프라이트로 굽기

- **참조 레이어**: PNG, JPEG 또는 WebP 참조 이미지를 밑그림(Underlay) 또는 오버레이(Overlay)로 불러와 확대, 이동, 회전, 불투명도, `1:1 픽셀` 전환 및 팔레트 스냅 스포이트 샘플링을 사용할 수 있습니다.
- **스케치를 스프라이트로 굽기**: **7가지 샘플링 모드**(*우세 색상*, *중앙값*, *대비 우선*, *최대 채도*, *가우시안*, *영역 평균*, *중심점*), 외곽선 경계 보호 기능이 포함된 **10가지 디더링 알고리즘**(*Bayer 2×2/4×4/8×8*, *Floyd-Steinberg*, *Atkinson*, *Burkes*, *Sierra Lite*, *Stucki*, *블루 노이즈*, *스캔라인*), 크로마키 배경 제거(원본 또는 픽셀화된 소스에서 플러드 필 또는 전역 제거) 및 대비/채도 조정을 통해 컨셉 아트나 AI 이미지를 선명한 픽셀 스프라이트로 변환합니다.

### 6. 절차적 VFX 및 애니메이션 생성기

- **불꽃 / VFX 생성기**: 프리셋, 디더링, 바람/난류 슬라이더, `액션 포인트` 방출기 추적 및 새 레이어로 원클릭 굽기를 지원하는 매끄러운 루프 불꽃, 연기, 플라즈마 생성.
- **천 물리 FX (Cloth Physics FX)**: 5가지 프리셋, 미리보기 위에서 직접 대화형 핀 배치, 바람/파동/돌풍 물리 시뮬레이션, 동적 주름 셰이딩, 팔레트 스냅 및 매끄러운 `4/6/8/12/16`프레임 루프 굽기로 망토, 깃발, 배너, 머리카락, 치마를 애니메이션화합니다.
- **2.5D 라이트 및 텍스처 엔진**: 자동 베벨 및 직접 그릴 수 있는 깊이/양각/기울기 맵(`돌출`, `평면`, `깊음`, `발광`, `기울기`), 활성 팔레트에 엄격히 양자화되는 **최대 4개의 드래그 가능한 컬러 조명**, 5가지 절차적 미세 양각 텍스처(`돌`, `금속`, `나무`, `벽돌`, `비늘`), 그리고 `정적 / 공전 / 스윕 / 펄스` 심리스 조명 루프 굽기 지원.
- **스프라이트 충돌 물리 파티클 생성기**: 6가지 프리셋(`불꽃 튀김`, `비`, `눈`, `먼지`, `슬라임`, `불씨`), 4가지 방출기(`점`, `선`, `원`, `스프라이트 테두리`), 불투명 스프라이트 실루엣 및 바닥에 대한 서브스텝 픽셀 충돌과 표면 법선 반사, 3색 수명 그라디언트, 팔레트 스냅 및 심리스 루프 굽기.
- **스타일 픽셀 텍스트**: 순수 Rust 내장 픽셀 퍼펙트 비트맵 글꼴 3종(라틴 및 키릴 문자 완전 지원 `Classic 5×7`, `Compact 3×5`, `Bold 7×7`), 5가지 스타일 프리셋(`Arcade Gold`, `RPG Dialog`, `Cyber Neon`, `Damage Pop`, `Stone Carved`), Bayer 2×2 디더링 그라디언트, 외곽선, 그림자 및 선택적 웨이브 애니메이션.
- **절차적 애니메이션 생성기**: *히트 플래시*, *잔상*, *자동 대기*, *컬러 사이클링* 및 *지면 그림자* 애니메이션을 아틀라스에 직접 생성합니다.
- **베기 궤적 생성기**: 회전 각도, 두께, 페이드를 사용자 지정하여 근접 무기 휘두르기 궤적을 합성합니다.
- **래핑 오프셋**: 심리스 타일을 만들기 위해 실시간 미리보기와 함께 캔버스 픽셀을 가로/세로로 감싸며 이동합니다.

### 7. 정밀 선택, RotSprite 및 Scale2x

- **선택 도구 모음**: 사각 선택, 스캔라인 0이 아닌 감기 규칙 다각형 올가미, 마술봉, 확장 / 축소 / 테두리(원형, 사각형, 마름모), 선택 반전, 삭제 및 프레임 간 클립보드 복사/잘라내기/붙여넣기.
- **픽셀 안전 변환**: **RotSprite** 또는 최근접 이웃 보간을 사용한 임의 각도 회전(<kbd>Ctrl</kbd>+<kbd>Shift</kbd>+<kbd>R</kbd>) 및 흐림 없는 **Scale2x** 업스케일링.
- **캔버스 인체공학**: 알파 잠금, 임시 뷰 좌우 반전(<kbd>Alt</kbd>+<kbd>F</kbd>), 눈금자 및 안내선(<kbd>Ctrl</kbd>+<kbd>R</kbd>), `3×3`·가로·세로 바둑판식 래핑 드로잉과 함께 사용하는 **8방향 / 대각선 대칭**.

### 8. 픽셀 필터, 라이브 FX 및 실험적 펜 메뉴

- **픽셀 필터**: 실시간 캔버스 미리보기를 지원하는 곡선(RGB + R/G/B 채널), 포스터리제이션, 채도 감소(Rec.709 휘도) 및 잡티 제거.
- **라이브 FX**: 캔버스/팔레트 스포이트가 있는 색상 바꾸기(<kbd>Shift</kbd>+<kbd>R</kbd>), HSV 색상 조정(<kbd>Ctrl</kbd>+<kbd>U</kbd>), 자동 외곽선 생성기(바깥쪽/안쪽, 원형/사각형/마름모 연결), 3×3 컨볼루션 커널(흐림, 선명하게, 경계선 검출, 엠보싱) 및 원클릭 고립 픽셀 정리.
- **펜 메뉴 (실험적)**: 태블릿 필압 역학(크기 / 불투명도), 브러시 안정화 슬라이더 + 숫자 입력 및 브러시 프리셋을 위한 깔끔하게 분리된 상단 메뉴.

### 9. 팔레트 관리, 캐릭터 스킨 및 컬러 램프

- **25개 이상의 내장 팔레트**: DawnBringer(DB8, DB16, DB32), Windows 95, Game Boy, PICO-8, C64, NES, Endesga 32, Solarized, Sweetie 16 등.
- **가져오기 및 내보내기**: `.gpl`, `.pal`, `.hex`, Adobe Color Table(`.act`) 및 `.png` 견본 지원.
- **캐릭터 스킨(팔레트 교체) 및 램프**: 즉시 아틀라스 전체에 다시 매핑되는 이름 지정 스킨(기본, 골드, 그림자 등) 정의, 디더링을 적용한 팔레트 매핑 및 자동 2점 컬러 램프 생성.

### 10. 스마트 아틀라스 패킹, .aseprite 왕복 변환 및 게임 엔진 내보내기

- **스마트 아틀라스 패커**: 빈 여백 잘라내기, 2의 거듭제곱(POT) 크기 조정, 테두리 확장(텍스처 번짐 제거), **빈 프레임 건너뛰기**, 태그와 슬라이스를 정확히 다시 매핑하면서 **동일한 프레임 한 번만 저장**.
- **바이너리 `.aseprite` / `.ase` 가져오기 및 내보내기**: 레이어, 그룹, 연결된 셀, 블렌드 모드, 프레임 지속 시간, 태그 및 슬라이스(8비트 인덱스 및 RGBA) 왕복 변환.
- **엔진 및 에셋 내보내기**: 순수 Rust **WebM 비디오 내보내기**(화질/배율/FPS 프리셋 지원 `.webm` VP8 인코더), Godot 4 `SpriteFrames`(`.tres`), 표준 스프라이트 시트 JSON, 애니메이션 `GIF`(배경 처리 포함), 애니메이션 `APNG`, Windows `.ico` / `.cur`(피벗 핫스팟 포함), PNG 시퀀스 `.zip`, 그리고 애니메이션 태그·레이어·9-슬라이스 파트별 **일괄 내보내기(.zip)**.
- **시트 슬라이서 및 대화형 9-슬라이스**: 원본 시트에서 프레임 경계를 자동 감지하고 원클릭 JSON 내보내기로 확장 가능한 9-슬라이스 UI 상자를 테스트합니다.

### 11. 클래식한 인체공학, 35가지 테마, 37개 언어 및 충돌 복구

- **명령 팔레트 및 사용자 지정 단축키**: 명령 팔레트로 모든 작업을 검색하고, 충돌 방지 기능으로 단축키를 재설정하며, 그룹화된 단일 화면 단축키 모달(<kbd>F1</kbd>)에서 모든 바인딩을 확인합니다.
- **집중 모드 및 멀티 탭**: <kbd>Tab</kbd>으로 모든 패널을 숨기고, 탭에서 여러 열린 프로젝트를 작업하며, 시작 화면이나 `파일 → 최근 항목 열기`에서 최근 파일에 접근합니다.
- **35가지 테마 및 37개 언어**: 스튜디오 다크/라이트, 시스템(라이트 타임라인 자동 동기화), CRT 터미널 및 레트로 콘솔/PC 테마(모두 WCAG AA 대비 검증 완료)와 **37개 언어의 완전한 네이티브 UI 번역**.
- **자동 저장 및 작업 내역**: 충돌 복구 기능이 포함된 45초 논블로킹 백그라운드 자동 저장, 원자적 컴패니언 쓰기 및 작업 내역(Visual History) 실행 취소/다시 실행.

### 12. 타일맵 및 타일셋 스튜디오

- **양방향 레이어 변환**: 모든 픽셀 레이어를 `8×8`, `16×16`, `24×24`, `32×32` 타일맵으로 변환하고 완전한 Undo 지원과 함께 다시 픽셀(활성 레이어 또는 새 레이어)로 구울 수 있습니다.
- **실시간 동기화 `타일` & `픽셀` 모드**: `타일 모드`에서 `수평 반전`, `수직 반전`, `90° 회전` 변환으로 타일을 배치·지우기·스포이트 추출하거나, `픽셀 모드`에서 개별 타일 픽셀을 그리면 맵 전체의 모든 인스턴스가 즉시 동기화됩니다.
- **타일셋 최적화 및 내보내기**: **중복 병합**(선택적으로 반전/회전 대칭 타일 일치 포함)으로 중복 타일을 제거하고, **미사용 타일 제거**로 불필요한 타일을 정리하며, 컴팩트한 **Tilemap JSON**을 복사하거나 최적화된 **타일셋 시트**를 새 레이어로 구울 수 있습니다.

### 13. 내장 데스크톱 MCP 서버 (40개 AI 에이전트 도구 및 PNG 비전)

OniAnvil 데스크톱 빌드에는 로컬 **Model Context Protocol (MCP)** 서버(`도움말 → MCP 서버 (AI 에이전트)...`)가 내장되어 있어 AI 코딩 및 아트 에이전트(Claude, Cursor, Antigravity 및 모든 MCP 클라이언트)가 열린 스프라이트 프로젝트를 안전하게 검사, 드로잉, 애니메이션화, 필터 적용 및 내보내기할 수 있습니다.

- **로컬 우선 및 안전 설계**: `127.0.0.1:7842/mcp`에만 엄격히 바인딩되며(Streamable HTTP + JSON-RPC 2.0, `GET /health`), 기본 비활성화 상태이고 선택적 **Bearer 토큰** 인증, 실시간 **최근 에이전트 활동** 감사 로그, 원클릭 **MCP 설정 JSON 복사** 버튼, 창이 비활성 상태여도 동작하는 백그라운드 브리지를 제공하며 모든 변경 도구를 완전한 **Undo/Redo**로 감쌉니다.

```json
{
  "mcpServers": {
    "onianvil": {
      "url": "http://127.0.0.1:7842/mcp"
    }
  }
}
```

| 카테고리 | 수 | 구현된 MCP 도구 |
|:---|:---:|:---|
| **프로젝트, 탐색 및 기록** | 8 | `new_project`, `get_project_info`, `select_frame`, `select_layer`, `set_fps`, `set_animation_tag`, `undo`, `redo` |
| **비전 및 픽셀 검사** | 3 | `render_frame_png` *(base64 PNG 이미지 콘텐츠)*, `render_spritesheet_png` *(base64 PNG 아틀라스)*, `get_frame_pixels` |
| **드로잉 프리미티브 및 픽셀 그리드** | 6 | `set_pixels`, `draw_pixel_grid` *(ASCII 팔레트 아트)*, `draw_line`, `draw_rect`, `draw_ellipse`, `flood_fill` |
| **프레임 작업 및 변환** | 7 | `add_frame`, `duplicate_frame`, `copy_frame`, `delete_frame`, `clear_frame`, `flip_frame`, `shift_frame` |
| **레이어 및 블렌딩** | 6 | `add_layer`, `delete_layer`, `rename_layer`, `set_layer_props` *(표시 여부, 불투명도, 블렌드 모드, 잠금)*, `move_layer`, `merge_layer_down` |
| **팔레트** | 4 | `get_palette`, `set_palette`, `list_palettes`, `apply_builtin_palette` |
| **필터, 절차적 FX 및 보간** | 3 | `apply_filter` *(outline, hsv, blur, sharpen, emboss, edge_detect, despeckle, posterize, desaturate, clean_stray)*, `run_proc_anim` *(hit_flash, auto_idle, afterimage, ground_shadow, colour_cycling)*, `generate_inbetween` |
| **피벗, 소켓 및 내보내기** | 3 | `set_pivot`, `set_action_point`, `export_asset` *(png, gif, apng, webm, aseprite, godot_tres, json)* |

---

## 조작 및 키보드 단축키

> [!NOTE]
> macOS에서는 아래에 **<kbd>Ctrl</kbd>**이 표시된 모든 곳에 **<kbd>Command (⌘)</kbd>**를 사용하세요.

| 단축키 | 도구 / 동작 | 설명 |
|:---|:---|:---|
| <kbd>B</kbd> | **연필** | 선택적 픽셀 퍼펙트 모드가 포함된 1px 정밀 드로잉 |
| <kbd>E</kbd> | **지우개** | 픽셀을 투명하게 지우기 |
| <kbd>I</kbd> / <kbd>Alt</kbd> | **스포이트** | 캔버스 픽셀 또는 참조 스케치에서 색상 추출 |
| <kbd>G</kbd> | **페인트통 / 그라디언트** | 페인트통 채우기와 디더 그라디언트 간 전환 |
| <kbd>L</kbd> | **직선** | 실시간 미리보기 및 Shift 스냅이 적용된 직선 그리기 |
| <kbd>C</kbd> | **곡선** | 3클릭 2차 베지어 곡선 도구 |
| <kbd>U</kbd> | **직사각형** | 기하학적 직사각형 및 정사각형 외곽선/채우기 |
| <kbd>O</kbd> | **타원** | 기하학적 타원 및 원형 외곽선/채우기 |
| <kbd>D</kbd> | **디더링 브러시** | 체크무늬 디더링 행렬 패턴 그리기 |
| <kbd>S</kbd> | **셰이딩 도구** | 팔레트 램프를 따라 증분식 밝게 / 어둡게 |
| <kbd>Y</kbd> / <kbd>K</kbd> / <kbd>J</kbd> | **스프레이 / 문지르기 / 흩뿌리기** | 텍스처 스프레이, 사전 곱셈 문지르기 및 스탬프 흩뿌리기 |
| <kbd>M</kbd> | **사각 선택** | 움직이는 점선 테두리가 있는 사각형 영역 선택 |
| <kbd>Q</kbd> | **올가미 선택** | 자유 다각형 영역 선택 |
| <kbd>W</kbd> | **마술봉** | 연속된 동일 색상 영역 선택 |
| <kbd>P</kbd> | **피벗 포인트** | 스프라이트 원점 및 액션 포인트 배치 |
| <kbd>Tab</kbd> / <kbd>Alt</kbd>+<kbd>F</kbd> | **집중 모드 / 뷰 반전** | 측면 패널 숨기기(<kbd>Tab</kbd>) 또는 캔버스 뷰 좌우 반전(<kbd>Alt</kbd>+<kbd>F</kbd>) |
| <kbd>X</kbd> | **색상 전환** | 전경색과 배경색 교체 |
| <kbd>[</kbd> / <kbd>]</kbd> | **브러시 크기** | 브러시 크기 감소 / 증가 (`1..=32`) |
| <kbd>Ctrl</kbd> / <kbd>Command (⌘)</kbd> + <kbd>C</kbd> | **복사** | 선택한 픽셀을 시스템 클립보드로 복사 |
| <kbd>Ctrl</kbd> / <kbd>Command (⌘)</kbd> + <kbd>X</kbd> | **잘라내기** | 선택한 픽셀을 시스템 클립보드로 잘라내기 |
| <kbd>Ctrl</kbd> / <kbd>Command (⌘)</kbd> + <kbd>V</kbd> | **붙여넣기** | 클립보드의 픽셀을 활성 프레임에 붙여넣기 |
| <kbd>Delete</kbd> / <kbd>Backspace</kbd> | **삭제** | 활성 선택 영역 내부의 픽셀 지우기 |
| <kbd>Ctrl</kbd> / <kbd>Command (⌘)</kbd> + <kbd>A</kbd> | **모두 선택** | 활성 프레임의 모든 픽셀 선택 |
| <kbd>Ctrl</kbd> / <kbd>Command (⌘)</kbd> + <kbd>D</kbd> / <kbd>Esc</kbd> | **선택 해제** | 활성 선택 마스크 해제 |
| <kbd>Ctrl</kbd> / <kbd>Command (⌘)</kbd> + <kbd>Shift</kbd> + <kbd>I</kbd> | **선택 반전** | 활성 선택 마스크 반전 |
| <kbd>Ctrl</kbd> / <kbd>Command (⌘)</kbd> + <kbd>Shift</kbd> + <kbd>D</kbd> | **프레임 복제** | 타임라인에서 활성 프레임 복제 |
| <kbd>Ctrl</kbd> / <kbd>Command (⌘)</kbd> + <kbd>Alt</kbd> + <kbd>C</kbd> | **캔버스 크기** | 9-그리드 캔버스 크기 조정 및 앵커 고정 모달 열기 |
| <kbd>Enter</kbd> / <kbd>Ctrl</kbd>+<kbd>Space</kbd> | **재생 / 일시 정지** | 타임라인 애니메이션 재생 전환 |
| <kbd>Shift</kbd> + <kbd>R</kbd> | **색상 바꾸기** | 실시간 미리보기가 포함된 색상 바꾸기 모달 열기 |
| <kbd>Ctrl</kbd> / <kbd>Command (⌘)</kbd> + <kbd>U</kbd> | **색상 조정** | HSV 색조 / 채도 / 대비 모달 열기 |
| <kbd>Ctrl</kbd> / <kbd>Command (⌘)</kbd> + <kbd>Shift</kbd> + <kbd>R</kbd> | **임의 각도 회전** | 임의 각도 회전 모달 열기 (RotSprite) |
| <kbd>Ctrl</kbd> / <kbd>Command (⌘)</kbd> + <kbd>Z</kbd> | **실행 취소** | 마지막 캔버스 획 또는 도구 작업 취소 |
| <kbd>Ctrl</kbd> / <kbd>Command (⌘)</kbd> + <kbd>Y</kbd> / <kbd>Ctrl</kbd>/<kbd>Command (⌘)</kbd>+<kbd>Shift</kbd>+<kbd>Z</kbd> | **다시 실행** | 이전에 취소한 작업 다시 실행 |
| <kbd>Space</kbd> + 드래그 / 휠 클릭 | **캔버스 이동** | 캔버스 좌표를 따라 부드러운 무한 패닝 |
| <kbd>Ctrl</kbd> / <kbd>Command (⌘)</kbd> + 휠 / <kbd>+</kbd> / <kbd>-</kbd> | **확대/축소** | 마우스 커서 중심의 선명한 픽셀 줌 |
| <kbd>1</kbd> / <kbd>2</kbd> | **보기 모드** | 프레임 보기(<kbd>1</kbd>)와 아틀라스 보기(<kbd>2</kbd>) 간 전환 |
| <kbd>F</kbd> | **캔버스 맞추기** | 작업 공간 중앙에 활성 프레임 자동 맞춤 |
| <kbd>F1</kbd> | **도움말** | 키보드 단축키 모달 열기 |

---

## 시작하기

### 독립 실행형 바이너리

**[GitHub Releases](https://github.com/rbm13s/OniAnvil/releases/latest)**에서 사전 컴파일된 독립 실행형 바이너리를 다운로드하거나 **[itch.io](https://rbm13s.itch.io/onianvil)**를 통해 설치하세요:

- **Windows**: `OniAnvil-1.5.0-windows-x86_64.zip`을 다운로드하여 압축을 풀고 `OniAnvil.exe`를 더블 클릭하세요.
- **Linux**: `OniAnvil-1.5.0-linux-x86_64.tar.gz`(포터블)를 다운로드하거나 Debian/Ubuntu 패키지 `onianvil_1.5.0_amd64.deb`를 설치하세요:
  ```bash
  sudo dpkg -i onianvil_1.5.0_amd64.deb
  ```
- **macOS**: `OniAnvil-1.5.0-macos-universal.zip`을 다운로드하여 압축을 풀고 `OniAnvil.app`을 응용 프로그램 폴더로 드래그하세요. 유니버설 바이너리는 Apple Silicon(M1/M2/M3/M4) 및 Intel Mac 모두에서 네이티브로 실행됩니다.
- **Web**: 별도 설치 없이 브라우저에서 바로 실행하세요: **[WebAssembly 앱 실행](https://rbm13s.github.io/OniAnvil/app/?lang=ko)**.
  > [!WARNING]
  > WebAssembly(브라우저) 빌드는 **실험적(Experimental)** 상태입니다. 브라우저 샌드박스 제약, WebGL/WebGPU 차이, 클립보드 제한으로 인해 네이티브 데스크톱 버전에 비해 사소한 그래픽 결함이나 성능 저하가 발생할 수 있습니다. 실제 제작 작업에는 네이티브 데스크톱 빌드를 강력히 권장합니다.

---

### 소스에서 빌드하기

#### 사전 요구 사항
- **Rust 도구 모음**: [rustup.rs](https://rustup.rs/)를 통해 Rust(1.88 이상 권장)를 설치하세요:
  ```bash
  curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
  ```
- **Linux 빌드 종속성** (Debian/Ubuntu):
  ```bash
  sudo apt-get update
  sudo apt-get install -y build-essential pkg-config libxcb-render0-dev libxcb-shape0-dev \
    libxcb-xfixes0-dev libxkbcommon-dev libxkbcommon-x11-dev libssl-dev libgtk-3-dev libgl1-mesa-dev
  ```

#### 1. 네이티브 데스크톱 버전 컴파일 및 실행
```bash
# 저장소 복제
git clone https://github.com/rbm13s/OniAnvil.git
cd OniAnvil

# 테스트 스위트 실행
cargo test

# 최적화된 릴리스 바이너리 빌드 및 실행
cargo run --release
```

#### 2. WebAssembly 버전 컴파일 (Trunk 사용)
```bash
# wasm32 컴파일 타깃 및 Trunk 빌더 설치
rustup target add wasm32-unknown-unknown
cargo install --locked trunk

# 핫 리로드가 지원되는 로컬 개발 서버 실행
trunk serve

# docs/app/에 최적화된 릴리스 파일 빌드
./build_wasm.sh        # Linux/macOS
./build_wasm.ps1       # Windows PowerShell
```

---

## 파일 형식 및 컴패니언 아키텍처

OniAnvil은 독점 바이너리 형식을 지양합니다. 모든 프로젝트는 버전 관리가 가능한 두 개의 깔끔한 파일로 구성됩니다:

```
my_character/
├── my_character.png            # 표준 PNG 스프라이트 시트 아틀라스 (모든 엔진이나 뷰어에서 열기 가능)
└── my_character.onianvil.json   # 컴패니언 메타데이터 사이드카
```

`.onianvil.json` 사이드카 파일에는 다음 정보가 저장됩니다:
- 캔버스 격자 설정: 프레임 크기, 열 개수, 프레임 수.
- 레이어 계층 구조: 트랙 이름, 불투명도 수준, 표시 플래그, 잠금 상태.
- 애니메이션 태그: 이름, 시작/종료 프레임 인덱스, 재생 방향(정방향, 역방향, 핑퐁), 프레임 지속 시간.
- 팔레트 정의: 활성 색상 견본, 이름 지정 스킨 변형, 활성 스킨 인덱스.
- 참조 스케치 상태: 이미지 경로, 배율, 이동 오프셋, 회전, 불투명도, 레이어 모드.
- 피벗 포인트: 사용자 지정 액션 포인트, 무기 앵커 및 충돌 중심.

---

## 기여 및 감사의 말

기여, 버그 제보 및 기능 제안을 언제나 환영합니다!
1. GitHub에서 저장소를 포크(Fork)하세요.
2. 기능 브랜치를 생성하세요: `git checkout -b feature/my-new-feature`.
3. 변경 사항을 커밋하세요: `git commit -am 'Add new pixel tool'`.
4. 브랜치에 푸시하세요: `git push origin feature/my-new-feature`.
5. Pull Request를 열어주세요.

### 감사의 말
- 시작 데모 스프라이트 **"Cat 2D Pixel Art"**는 **xzany**님이 제작했습니다([itch.io 프로젝트 페이지](https://xzany.itch.io/cat-2d-pixel-art)).
- 훌륭한 **[egui](https://github.com/emilk/egui)** GUI 라이브러리와 **[wgpu](https://wgpu.rs/)** 그래픽 생태계를 기반으로 구축되었습니다.
- UI 아이콘은 @fontawesome의 **[Font Awesome Free](https://fontawesome.com)**에서 제공됩니다(아이콘: CC BY 4.0, 글꼴: SIL OFL 1.1, 코드: MIT 라이선스).
- 엄선된 레트로 팔레트에는 **DawnBringer**(Richard Fhager)가 제작한 **DB8**, **DB16**, **DB32**([DawnBringer Palettes](https://github.com/geoffb/dawnbringer-palettes))와 클래식 **Windows 95 (256)** 팔레트가 포함되어 있습니다.

---

## 라이선스 및 면책 조항

이 프로젝트는 **[MIT 라이선스](../LICENSE)**에 따라 배포됩니다. 상업적 및 개인적 게임 개발 파이프라인에서 OniAnvil을 자유롭게 사용, 수정, 배포 및 통합할 수 있습니다.

### 보증의 부인 및 책임의 제한
> [!IMPORTANT]
> **OniAnvil**은 명시적이든 묵시적이든 어떠한 종류의 보증이나 조건 없이 **"있는 그대로(AS IS)"** 및 **"사용 가능한 상태로(AS AVAILABLE)"** **무료**로 배포됩니다.
> 
> 어떠한 경우에도 저작자, 저작권 소유자 또는 기여자는 본 소프트웨어의 사용 또는 사용 불능으로 인해 발생하는 직접적, 간접적, 부수적, 특별, 징벌적 또는 결과적 손해(데이터 손실, 파일 손상, 하드웨어 고장, 이익 손실 또는 영업 중단 포함하되 이에 국한되지 않음)에 대해 그러한 손해의 가능성을 사전에 통지받았더라도 책임을 지지 않습니다. 본 프로그램 사용에 따른 모든 책임과 위험은 사용자 본인에게 있습니다.
