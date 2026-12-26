![pack-fit 실제 실행 화면에서 가방을 회전하고 확장한 뒤 노트북과 무게 기준을 바꾸는 과정](docs/demo.gif)

▶ 바로 써 보기 / Try it now: 저장소 오른쪽 About 링크 (repo About link)

일반 기준 추정치·탑승 전 항공사 규정 확인 / General estimate; confirm your airline rules before boarding.

# pack-fit · 기내 수하물 체크

내 가방과 짐을 입력하면 크기, 무게, 수납 가능 여부를 함께 확인합니다. 기본 화면에는 예시 물품 5개가 들어 있습니다. **확장 지퍼**를 켜면 폭이 38 cm에서 42 cm로 늘고, 40 cm 기준을 넘은 부분이 빨갛게 표시됩니다.

[데스크톱 1280×800](docs/desktop.png) · [모바일 390×844](docs/mobile.png) · [WebGL2가 없는 환경](docs/fallback.png)

## 사용 방법

1. **내 가방**에서 본체의 길이, 폭, 두께와 빈 가방 무게를 입력합니다. 20·24·28인치 캐리어와 소프트 백팩은 모두 근사치입니다. 확장 시 내부와 외부 폭에 4 cm를 더합니다. 바퀴·손잡이를 포함하면 외부 길이에만 3 cm를 더합니다. 부속품을 포함한 실측값을 직접 입력했다면 이중으로 더하지 마세요.
2. **반입 기준**에서 일반 규격을 고릅니다. 수정 버튼으로 치수나 합계, 허용 무게를 바꿀 수 있습니다. 무게 0은 제한 미지정입니다. 다른 프리셋을 선택하면 새 기본값이 적용됩니다.
3. **물품 추가**에서 아이콘을 누르고 **담은 물품**에서 치수와 무게를 수정합니다. 최대 32개까지 추가할 수 있습니다. 모바일에서는 하단 **가방·규정**, **물품 관리**, **배터리**를 사용합니다.
4. **자동 배치**는 부피가 큰 물품부터 바닥에 가까운 빈자리를 찾고 여섯 방향을 시도합니다. 가방 크기를 바꾸거나 물품을 추가하거나 치수를 수정하면 다시 배치합니다. 물품을 드래그하거나 선택 후 회전하세요. 위에서 길이와 폭, 옆에서 길이와 높이를 조정합니다. 충돌하는 이동은 무시합니다. 원근 화면의 빈 곳을 끌면 시점이 회전합니다. 휠 또는 +/−로 확대·축소합니다. WebGL2를 사용할 수 없으면 2D 위·옆 화면으로 전환합니다.
5. **스냅샷 A**로 현재 물품을 저장하고, 변경 후 **A 비교**로 종류별 수량과 무게, 전체 부피를 비교합니다. **공유**는 현재 가방, 규정, 물품 위치·방향, 배터리와 A를 주소의 `#v1.` 뒤에 담습니다. 링크를 받은 사람은 이 값을 볼 수 있습니다. 카메라 시점은 저장하지 않습니다.

| 일반 기준 | 치수 | 무게 |
|---|---|---|
| 기내용 7 kg | 55 × 40 × 20 cm | 7 kg |
| 기내용 10 kg | 55 × 40 × 20 cm | 10 kg |
| 세 변의 합 | 합계 115 cm | 12 kg |
| 개인 소지품 | 40 × 30 × 15 cm | 미지정 |

**판정은 한 번에 한 가지씩** 표시합니다. 보조배터리 주의 → 크기 초과 → 무게 초과 → 안 들어감 순이며, 모두 통과하면 기내 OK입니다. 실측 비교의 차이는 현재값에서 기준을 뺀 값입니다. 양수는 초과입니다. 개별 치수 기준의 세 변 합은 참고용이고 합계 기준의 점선은 외형 비율을 유지한 예시입니다.

빈 가방과 미배치 물품까지 무게에 포함합니다. 남은 공간과 적재율은 직육면체 본체와 배치된 물품 부피로 계산합니다. 1 L는 1,000 cm³입니다. 벽 두께, 곡면, 압축, 무게중심과 지지력은 모델에 포함되지 않습니다. 빈 부피가 있어도 모양 때문에 들어가지 않을 수 있고 탐욕 배치는 최적해를 보장하지 않습니다.

## 보조배터리

`Wh = mAh × V ÷ 1,000`입니다. 기본 전압은 3.7 V입니다. 20,000 mAh는 74 Wh, 27,000 mAh는 99.9 Wh입니다. 제품 표시 전압과 정격 Wh를 확인하세요.

- [일반 리튬 전지 안내](https://www.iata.org/en/youandiata/travelers/batteries/)에 따라 100 Wh 이하는 일반 구간, 100 Wh 초과 160 Wh 이하는 항공사 승인 구간, 160 Wh 초과는 반입 금지로 분류합니다.
- **보조배터리는 위탁 금지입니다.** [IATA 승객 안내 표](https://www.iata.org/contentassets/6fea26dd84d24b26a7a1fd5788561d6e/passengers_travelling_with_lithium_batteries.pdf#page=7)는 일반 승인 구간에서도 100 Wh를 초과하는 보조배터리를 금지합니다. [ICAO 안내](https://www.icao.int/news/new-power-bank-restrictions-will-safeguard-international-aviation)에 따라 1인당 최대 2개로 제한하고 비행 중 보조배터리를 충전하지 마세요. 단자를 보호하고 기내에 휴대하세요.
- 이 앱은 IATA·ICAO 일반 안내를 바탕으로 한 추정 도구입니다. 운항 항공사와 출발지·경유지의 최신 규정을 확인하세요.

## 빌드와 확인

Rust stable, Trunk 0.22.2, Python 3.10 이상(`python`), Git과 Bash를 사용합니다. Python은 빌드 경로 정리와 점검에 사용합니다. 정적 배포본은 브라우저에서만 실행됩니다.

```sh
rustup target add wasm32-unknown-unknown
rustup component add rustfmt clippy
cargo install trunk --version 0.22.2 --locked
cargo fmt --check
cargo test --locked
cargo clippy --locked --all-targets -- -D warnings
cargo clippy --locked --target wasm32-unknown-unknown -- -D warnings
trunk build --release
bash tools/privacy_check.sh
python tools/browser_check.py --serve
```

마지막 명령으로 로컬 서버를 열고 브라우저에서 `localhost:8080/pack-fit/`에 접속합니다. 배포할 때는 `dist`의 내용을 `/pack-fit/`에 둡니다. 서버가 WASM에 `application/wasm`을 보내야 합니다.

```sh
python -m pip install playwright Pillow
python -m playwright install chromium
python tools/browser_check.py
python tools/browser_check.py --capture
```

기존 Chromium 실행 파일은 `CHROMIUM` 환경 변수로 지정할 수 있습니다. 검사 스크립트는 임시 포트에서 같은 하위 경로를 사용해 두 화면의 스크롤, 요청, 오류, 판정과 조작을 검사합니다. 마지막 명령은 실제 화면을 녹화해 GIF와 PNG를 갱신합니다.

- `src/lib.rs`에 브라우저 의존성이 없는 계산·배치·링크 검증 코드가 있습니다. 길이는 mm, 무게는 g, 전압은 0.01 V 단위 정수입니다. `src/ui.rs`와 `src/scene.rs`는 Rust와 web-sys로 UI 및 WebGL2·Canvas 화면을 구현합니다.
- 외부 런타임 요청, 분석 도구나 서버 저장소가 없습니다. CSP는 같은 출처의 스크립트와 WASM 컴파일을 허용합니다. `tools/clean_build.py`는 컴파일 경로를 같은 길이로 가리고 무결성 해시를 갱신합니다. 개인정보 검사는 Git 추적 파일과 무시되지 않은 미추적 파일, 빌드 결과를 검사하며 합성 입력으로 탐지 동작을 확인합니다. 패턴 검사의 한계가 있으니 게시 전 변경 내용을 검토하세요.
- 푸시마다 GitHub Actions가 검사합니다. 비공개 저장소에서 Pages를 사용할 수 있고 배포를 원할 때만 Pages 소스를 GitHub Actions로 설정하고 저장소 변수 `ENABLE_PAGES`를 `true`로 지정하세요. 이 경우에만 main에서 [아티팩트 업로드](https://github.com/actions/upload-pages-artifact) 및 [Pages 배포](https://github.com/actions/deploy-pages)를 실행합니다.

## English

pack-fit is a Korean-first carry-on estimator. Choose one of four generic limits above, enter measured body dimensions and empty weight, then edit the example load. Bag presets are approximate. Expansion adds 4 cm to width. Wheels and handles add 3 cm to exterior length only. Avoid double counting them in measured dimensions.

Drag a packed box to move it, select it to rotate, or drag empty space to orbit. Top and side views also work in the 2D fallback. Greedy packing uses rectangular volumes and can miss feasible arrangements. Weight includes unpacked items. The space meter counts only placed items. Snapshot A compares item totals. Shared URL fragments contain the full load and snapshot in readable form.

The general battery bands are up to 100 Wh, over 100 through 160 Wh requiring approval, and over 160 Wh prohibited. **Never check a power bank.** The linked IATA guidance prohibits power banks above 100 Wh even in the general approval band. Carry at most two, protect terminals, and do not recharge them in flight. Confirm current carrier and route rules.

Run the build commands above, then serve the contents of `dist` under `/pack-fit/`. The app runs entirely in the browser. The optional Playwright commands verify the release and regenerate the recorded demo. Every push runs checks. Pages upload and deployment require main and `ENABLE_PAGES=true`.

[MIT License](LICENSE)
