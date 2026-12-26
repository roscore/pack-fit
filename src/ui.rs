use crate::scene::{Scene, View};
use pack_fit::*;
use std::{cell::RefCell, rc::Rc};
use wasm_bindgen::{prelude::*, JsCast};
use web_sys::{
    Element, Event, HtmlDialogElement, HtmlInputElement, HtmlSelectElement, PointerEvent,
    WheelEvent,
};

fn win() -> web_sys::Window {
    web_sys::window().unwrap()
}
fn el(id: &str) -> Element {
    win().document().unwrap().get_element_by_id(id).unwrap()
}
fn html(id: &str, s: &str) {
    el(id).set_inner_html(s)
}
fn modal() -> HtmlDialogElement {
    el("modal").unchecked_into()
}
fn icon(key: &str) -> String {
    let d=match key{
 "bag"=>"M5 5h14a2 2 0 0 1 2 2v12a2 2 0 0 1-2 2H5a2 2 0 0 1-2-2V7a2 2 0 0 1 2-2ZM9 5V2h6v3M8 9v8m8-8v8M7 21v1m10-1v1",
 "rule"=>"M3 16 16 3l5 5L8 21zM13 6l3 3M10 9l2 2m-5 1 3 3",
 "power"|"4"=>"M8 4h8a2 2 0 0 1 2 2v14a2 2 0 0 1-2 2H8a2 2 0 0 1-2-2V6a2 2 0 0 1 2-2Zm2-2h4m-1 6-3 5h4l-3 5",
 "cube"=>"M12 2 2.5 7v10l9.5 5 9.5-5V7zM3 7l9 5 9-5m-9 5v10M7 5l10 5",
 "chart"=>"M3 3v18h18M8 16v-5m5 5V6m5 10V9",
 "items"=>"M3 3h7v7H3zM14 3h7v7h-7zM3 14h7v7H3zm14 0v7m-3.5-3.5h7",
 "list"=>"M9 5h12M9 12h12M9 19h12M3 5h1M3 12h1M3 19h1",
 "share"=>"M9 15l6-6m-5-3 1-1a5 5 0 0 1 8 8l-2 2M7 9l-2 2a5 5 0 0 0 8 8l2-2",
 "save"=>"M5 21V4q0-2 2-2h10q2 0 2 2v17l-7-5z",
 "help"=>"M22 12a10 10 0 1 1-20 0 10 10 0 1 1 20 0ZM9 9a3 3 0 1 1 5 2q-2 1-2 3m0 3v.2",
 "edit"=>"m4 15 12-12 5 5-12 12-6 1zM14 5l5 5",
 "auto"=>"m10 4 2.3 6L19 12l-6.7 2L10 21l-2-7-6-2 6-2zM19 2v5m-2.5-2.5h5M19 17v5m-2.5-2.5h5",
 "plus"|"7"=>"M5 12h14M12 5v14",
 "minus"=>"M5 12h14",
 "reset"=>"M3 9V3m0 6h6M3 9a9 9 0 1 1 1 8",
 "turn"=>"M4 12C-2 6 13 3 19 8s-1 10-12 9m3-4-4 4 4 4",
 "x"=>"M6 6l12 12M6 18 18 6",
 "ok"=>"M22 12a10 10 0 1 1-20 0 10 10 0 1 1 20 0ZM7.5 12l3 3 6-6",
 "warn"=>"M12 3 1 21h22zM12 9v5m0 3v.1",
 "arrow"=>"M3 12h17m-5-5 5 5-5 5",
 "down"=>"M6 9l6 6 6-6",
 "0"=>"M8 3 2 6l2 6 3-1v10h10V11l3 1 2-6-6-3q-4 6-8 0Z",
 "1"=>"m3 8 4-3 6 7 6 2q3 1 3 5H2V9zM2 16h19m-10-6-2 2m5 0-2 2",
 "2"=>"M2 9h20v10H2zM3 9V6h18v3M9 6V4h6v2M3 13h18m-6 0v2",
 "3"=>"M3 7h4l2-3h6l2 3h4v13H3zM16 13a4 4 0 1 1-8 0 4 4 0 1 1 8 0Z",
 "5"=>"M4 5h16v12H4zM4 17l-3 3h22l-3-3",
 "6"=>"M5 19V5q0-2 3-2h11v18H7a2 2 0 0 1 0-4h12M9 7h6",
 _=>return String::new()
 };
    format!(r#"<svg viewBox="0 0 24 24" aria-hidden="true"><path d="{d}"/></svg>"#)
}
fn btn(action: &str, key: &str, text: &str, class: &str) -> String {
    format!(
        r#"<button type="button" data-act="{action}" class="{class}">{}{text}</button>"#,
        icon(key)
    )
}
fn tool(action: &str, key: &str, title: &str) -> String {
    format!(
        r#"<button type="button" data-act="{action}" aria-label="{title}" title="{title}">{}</button>"#,
        icon(key)
    )
}
fn title(i: &str, t: &str) -> String {
    format!("<h2>{}{t}</h2>", icon(i))
}
fn row(a: &str, b: &str) -> String {
    format!("<div class=bar>{a}{b}</div>")
}
fn num(v: u32, scale: u32) -> String {
    (v as f64 / scale as f64).to_string()
}
fn field(k: &str, label: &str, v: u32, scale: u32, unit: &str) -> String {
    format!(
        r#"<label>{label}<span class=field><input type=number inputmode=decimal data-key="{k}" step="{}" value="{}" aria-label="{label}">{unit}</span></label>"#,
        1. / scale as f64,
        num(v, scale)
    )
}
fn dims(prefix: &str, d: Point) -> String {
    let inputs = ["길이", "폭", "두께"]
        .iter()
        .enumerate()
        .map(|(i, t)| field(&format!("{prefix}{i}"), t, d[i], 10, "cm"))
        .collect::<String>();
    format!("<div class=fields>{inputs}</div>")
}
fn select(k: &str, options: [&str; 4], i: usize) -> String {
    let items = options
        .iter()
        .enumerate()
        .map(|(j, t)| {
            format!(
                "<option value={j} {}>{t}</option>",
                if i == j { "selected" } else { "" }
            )
        })
        .collect::<String>();
    format!(
        "<div class=select><select data-key={k} aria-label={k}>{items}</select>{}</div>",
        icon("down")
    )
}
fn toggle(k: &str, t: &str, extra: &str, on: bool) -> String {
    format!("<button class=switch data-act={k} role=switch aria-checked={on}>{t} <small>{extra}</small><i></i></button>")
}
fn settings(s: &State) -> String {
    let bag = select(
        "bag",
        [
            "20인치 캐리어",
            "24인치 캐리어",
            "28인치 캐리어",
            "소프트 백팩",
        ],
        s.bag,
    );
    let mut presets = [
        "기내용 · 7 kg",
        "기내용 · 10 kg",
        "세 변의 합 · 12 kg",
        "개인 소지품",
    ];
    if RULES[s.rule] != (s.limits, s.total, s.cap) {
        presets[s.rule] = if s.total > 0 {
            "세 변의 합 · 직접 설정"
        } else {
            "개별 치수 · 직접 설정"
        };
    }
    let rule = select("rule", presets, s.rule);
    let summary = if s.total > 0 {
        format!("합계 {} cm", num(s.total, 10))
    } else {
        format!("{} cm", s.limits.map(|v| num(v, 10)).join(" × "))
    };
    let cap = if s.cap == 0 {
        "제한 없음".into()
    } else {
        format!("{} kg", num(s.cap, 1000))
    };
    let custom = if BAGS[s.bag] != (s.body, s.tare) {
        "직접 설정"
    } else {
        "근사치"
    };
    format!("<section class='card config'>{}{bag}{}{}<div class=toggles>{}{}</div></section><section class='card rules'>{}{rule}<p>{summary} <b>·</b> {cap}</p></section>",
 row(&title("bag","내 가방"),&format!("<small>{custom}</small>")),dims("body",s.body),field("tare","빈 가방 무게",s.tare,1000,"kg"),toggle("expand","확장 지퍼","폭 +4 cm",s.expanded),toggle("wheels","바퀴·손잡이 포함","길이 +3 cm",s.wheels),
 row(&title("rule","반입 기준"),&btn("rules","edit","수정","text")))
}
fn battery(s: &State) -> String {
    let count = s.batteries().count();
    let max = s
        .batteries()
        .map(|t| energy(t.mah, t.cv).0)
        .fold(0., f64::max);
    let wh = if count == 0 {
        "추가".to_string()
    } else {
        format!("{max} Wh")
    };
    let category = if max > 160. {
        "반입 금지"
    } else if max > 100. {
        "승인 구간 · 주의"
    } else if count > 2 {
        "수량 초과"
    } else if count > 0 {
        "100 Wh 이하"
    } else {
        ""
    };
    let heading = row(
        &title("power", "보조배터리"),
        &format!("<small>{count}개</small>"),
    );
    let class = if max > 100. || count > 2 { "bad" } else { "" };
    let arrow = icon("arrow");
    format!("<section class='card battery'>{heading}
       <button data-act=battery class='power {class}'><strong>{wh}</strong>{category}{arrow}</button>
       <small>위탁 수하물 금지 · 기내 휴대</small></section>")
}
fn palette() -> String {
    let buttons = NAMES
        .iter()
        .enumerate()
        .map(|(i, name)| btn(&format!("add{i}"), &i.to_string(), name, &format!("c{i}")))
        .collect::<String>();
    format!(
        "{}<div class=tiles>{buttons}</div>",
        row(
            &title("items", "물품 추가"),
            &btn("pack", "auto", "자동 배치", "primary")
        )
    )
}
fn items(s: &State, sel: Option<usize>) -> String {
    let mut rows = String::new();
    for (i, t) in s.items.iter().enumerate() {
        let label = if t.pos.is_none() {
            "<em>미배치</em>".into()
        } else {
            format!("{} kg", num(t.grams, 1000))
        };
        let k = t.kind;
        rows+=&format!("<div class='item c{k} {}'><button data-act=item{i}><i></i>{}<small>{label}</small>{}</button>{}</div>",if sel==Some(i){"selected"}else{""},NAMES[k],icon("edit"),tool(&format!("del{i}"),"x","삭제"));
    }
    if rows.is_empty() {
        rows = "<p>물품을 추가해 보세요.</p>".into()
    }
    format!(
        "{}<div class=rows>{rows}</div>",
        row(
            &title("list", "담은 물품"),
            &format!("<small>{}개</small>", s.items.len())
        )
    )
}
fn verdict(s: &State) -> String {
    let v = s.verdict();
    let (name, reason, fix) = match v {
        Verdict::Ok => (
            "기내 OK",
            "크기와 무게가 기준 이내예요.".into(),
            "탑승 전 항공사 규정을 확인하세요.",
        ),
        Verdict::Heavy => (
            "무게 초과",
            format!(
                "허용 무게보다 {} kg 무거워요.",
                num(s.weight() - s.cap, 1000)
            ),
            "무거운 물품을 덜어내세요.",
        ),
        Verdict::Unpacked => (
            "안 들어감",
            format!(
                "물품 {}개를 배치하지 못했어요.",
                s.items.iter().filter(|t| t.pos.is_none()).count()
            ),
            "큰 물품부터 크기를 줄여 보세요.",
        ),
        Verdict::Size => {
            let d = s.outside();
            let (k, n) = if s.total > 0 {
                ("세 변 합", sum(d) - s.total)
            } else {
                let i = (0..3).find(|&i| d[i] > s.limits[i]).unwrap();
                (["길이", "폭", "두께"][i], d[i] - s.limits[i])
            };
            (
                "크기 초과",
                format!("{k} 기준을 {} cm 초과했어요.", num(n, 10)),
                if s.expanded && k == "폭" && n <= 40 {
                    "확장 지퍼를 닫으세요."
                } else {
                    "더 작은 가방으로 바꿔 보세요."
                },
            )
        }
        Verdict::Battery => {
            let wh = s
                .batteries()
                .map(|t| energy(t.mah, t.cv).0)
                .fold(0., f64::max);
            if wh > 100. {
                (
                    "보조배터리 주의",
                    format!(
                        "{wh} Wh · {}",
                        if wh > 160. {
                            "반입 금지"
                        } else {
                            "일반 승인 구간"
                        }
                    ),
                    "100 Wh 이하 제품으로 바꾸세요.",
                )
            } else {
                (
                    "보조배터리 주의",
                    "보조배터리가 2개를 넘어요.".into(),
                    "2개 이하로 줄이세요.",
                )
            }
        }
    };
    let class = if v == Verdict::Ok { "pass" } else { "fail" };
    format!("<div class='{class}'><svg class=route viewBox='0 0 150 100'><path d='M0 96Q112 90 92 52T52 49Q45 90 124 19' stroke-dasharray='4 5'/><path fill='currentColor' stroke='none' d='m100 20 5-4 15 1 13-10q7-3 4 4l-10 12 1 17-4 4-5-16-9 7-1 6-3 2-2-8-8-3 3-2 6-1 8-7z'/></svg><h1>{}{name}</h1><p>{reason}</p><small>{}{fix}</small></div>",icon(if v==Verdict::Ok{"ok"}else{"warn"}),icon("arrow"))
}
fn metrics(s: &State) -> String {
    let out = s.outside();
    let mut rows = String::new();
    for (i, label) in ["길이", "폭", "두께", "세 변 합", "총 무게"]
        .iter()
        .enumerate()
    {
        let (now, limit, scale, unit) = match i {
            3 => (
                sum(out),
                if s.total > 0 { s.total } else { sum(s.limits) },
                10,
                "cm",
            ),
            4 => (s.weight(), s.cap, 1000, "kg"),
            _ => (out[i], s.limits[i], 10, "cm"),
        };
        let diff = if limit == 0 {
            "—".into()
        } else {
            format!("{:+}", (now as f64 - limit as f64) / scale as f64)
        };
        rows += &format!(
            "<tr><td>{label}</td><td>{} {unit}</td><td>{}</td><td class={}>{diff}</td></tr>",
            num(now, scale),
            if limit == 0 {
                "—".into()
            } else {
                num(limit, scale)
            },
            if limit > 0 && now > limit {
                "bad"
            } else {
                "delta"
            }
        );
    }
    let all = volume(s.inside());
    let used = s.used();
    let load = 100. * used as f64 / all as f64;
    format!("{}<table><thead><tr><th>항목</th><th>현재</th><th>기준</th><th>차이</th></tr></thead><tbody>{rows}</tbody></table><div class=volume>{}<progress max=100 value={load}></progress></div>",title("chart","실측 비교"),row(&format!("<span>남은 공간 <b>{:.1} L</b></span>",(all-used)as f64/1e6),&format!("<span>적재율 <b>{load:.0}%</b></span>")))
}
const GUIDE:&str="<p>일반 리튬 전지 기준</p><p>100 Wh 이하 · 일반 휴대 구간<br>100 Wh 초과 ~ 160 Wh 이하 · 항공사 승인 필요<br>160 Wh 초과 · 반입 금지</p><p class=warning>보조배터리는 위탁 금지. IATA 안내는 100 Wh 초과 보조배터리 반입을 금지합니다. 1인 2개 이하로 단자를 보호하고 기내에서 충전하지 마세요.</p><small>IATA / ICAO 일반 안내 · 기기 표시 Wh와 탑승 항공사의 최신 규정을 우선 확인하세요.</small>";
fn orientation(t: &Item) -> String {
    if t.pos.is_some() {
        format!("배치 방향　{} cm", t.size().map(|v| num(v, 10)).join(" × "))
    } else {
        "미배치".into()
    }
}
fn power_fields(i: usize, t: &Item) -> String {
    let (wh, band) = energy(t.mah, t.cv);
    let msg = match band {
        Band::Standard => "일반 구간",
        Band::Approval => "승인 구간 · 보조배터리 금지",
        Band::Forbidden => "반입 금지",
    };
    format!(
        "<div class=fields>{}{}</div><p class='result {}'>{wh} Wh · {msg}</p>",
        field(&format!("mah{i}"), "용량", t.mah, 1, "mAh"),
        field(&format!("cv{i}"), "전압", t.cv, 100, "V"),
        if band == Band::Standard { "" } else { "bad" }
    )
}
fn comparison(s: &State) -> String {
    let Some(a) = &s.snapshot else {
        return format!(
            "<p>현재 물품과 배치를 A로 저장한 뒤 변경 사항을 비교할 수 있어요.</p>{}",
            btn("save", "save", "현재 물품을 A로 저장", "primary")
        );
    };
    let mut rows = String::new();
    for (k, n) in NAMES.iter().enumerate() {
        let stat = |items: &[Item]| {
            let list = items.iter().filter(|t| t.kind == k);
            (list.clone().count(), list.map(|t| t.grams).sum::<u32>())
        };
        let ((na, wa), (nb, wb)) = (stat(a), stat(&s.items));
        if na + nb > 0 {
            rows +=
                &format!("<tr><td>{n}</td><td>{na}개 · {wa} g</td><td>{nb}개 · {wb} g</td></tr>")
        }
    }
    let stats = |v: &[Item]| {
        format!(
            "<b>{}개 · {} kg</b><br>{:.2} L",
            v.len(),
            num(v.iter().map(|t| t.grams).sum(), 1000),
            v.iter().map(|t| volume(t.dims)).sum::<u64>() as f64 / 1e6
        )
    };
    format!("<table><thead><tr><th>물품</th><th>스냅샷 A</th><th>현재</th></tr></thead><tbody>{rows}<tr><td>합계</td><td>{}</td><td>{}</td></tr></tbody></table><p>가방 무게 제외 · 미배치 물품 포함</p>{}",stats(a),stats(&s.items),btn("save","save","현재 물품으로 A 갱신","primary"))
}

#[derive(Clone, Copy)]
struct Drag {
    from: [f32; 2],
    angles: [f32; 2],
    item: Option<(usize, Point)>,
}
struct App {
    state: State,
    scene: Scene,
    selected: Option<usize>,
    drag: Option<Drag>,
    panel: String,
}
impl App {
    fn render(&mut self) {
        let s = &self.state;
        html(
            "actions",
            &format!(
                "{}{}{}",
                btn(
                    "compare",
                    "save",
                    if s.snapshot.is_some() {
                        "A 비교"
                    } else {
                        "스냅샷 A"
                    },
                    ""
                ),
                btn("share", "share", "공유", ""),
                tool("help", "help", "사용 안내")
            ),
        );
        html("settings", &(settings(s) + &battery(s)));
        html("palette", &palette());
        html(
            "tabs",
            &format!(
                "{}{}{}{}",
                btn("settings", "bag", "가방·규정", ""),
                btn("items", "items", "물품 관리", ""),
                btn("battery", "power", "배터리", ""),
                btn("pack", "auto", "자동 배치", "primary")
            ),
        );
        self.item_list();
        html("status", &verdict(s));
        html("metrics", &metrics(s));
        self.controls();
        self.draw();
        if modal().open() {
            self.dialog()
        }
    }
    fn item_list(&self) {
        html("packed", &items(&self.state, self.selected));
        if let Some(row) = el("packed").query_selector(".selected").unwrap() {
            let list = row.parent_element().unwrap();
            let bottom = row.get_bounding_client_rect().bottom();
            list.set_scroll_top((bottom - list.get_bounding_client_rect().bottom()).ceil() as i32);
        }
    }
    fn controls(&self) {
        let view = self.scene.camera.view;
        let mut buttons = String::new();
        for (k, t, v) in [
            ("orbit", "원근", View::Orbit),
            ("top", "위", View::Top),
            ("side", "옆", View::Side),
        ] {
            if v != View::Orbit || !self.scene.fallback() {
                buttons += &btn(k, "", t, if view == v { "active" } else { "" })
            }
        }
        html(
            "views",
            &format!(
                "{}<div class=segment>{buttons}</div>",
                title("cube", "패킹 시뮬레이터")
            ),
        );
        html(
            "mode",
            if self.scene.fallback() {
                "2D 평면도 · WebGL2 미지원"
            } else if self.state.total > 0 {
                "합계 기준 · 비례 표시"
            } else {
                "규격 가이드"
            },
        );
        html(
            "camera",
            &format!(
                "<div id=selection></div><span>{}{}</span><div>{}{}{}</div>",
                icon("turn"),
                if view == View::Orbit {
                    "빈 공간 드래그로 회전"
                } else {
                    "물품 드래그로 이동"
                },
                tool("minus", "minus", "축소"),
                tool("plus", "plus", "확대"),
                tool("reset", "reset", "시점 초기화")
            ),
        );
        let mut sel = String::new();
        if let Some(i) = self.selected {
            let t = &self.state.items[i];
            sel = format!(
                "{}{}{}",
                btn(&format!("item{i}"), "edit", NAMES[t.kind], ""),
                tool("rotate", "turn", "물품 회전"),
                tool("clear", "x", "선택 해제")
            )
        }
        html("selection", &sel);
    }
    fn draw(&mut self) {
        self.scene.draw(&self.state, self.selected)
    }
    fn open(&mut self, key: &str) {
        self.panel = key.into();
        self.dialog();
        if !modal().open() {
            let _ = modal().show_modal();
        }
    }
    fn dialog(&self) {
        let s = &self.state;
        let (heading, body) = match self.panel.as_str() {
            "compare" => ("스냅샷 A", comparison(s)),
            "settings" => ("가방·규정", settings(s)),
            "items" => ("물품 관리",format!("{}<hr>{}",palette(),items(s,self.selected))),
            "rules" => {
                let d=if s.rule==2 {field("total","세 변의 합",s.total,10,"cm")} else {dims("limit",s.limits)};
                let cap=field("cap","허용 무게",s.cap,1000,"kg");
                let restore=btn("restore","reset","기본값 복원","");
                ("반입 기준 수정",format!("{d}{cap}<p>무게 제한이 없으면 0을 입력하세요.</p>{restore}"))
            }
            "battery" => {
                let mut out=String::new();
                for (i,t)in s.items.iter().enumerate().filter(|(_,t)|t.kind==POWER){
                    out+=&power_fields(i,t);
                }
                let add=btn("add4","plus","보조배터리 추가","");
                ("보조배터리 계산",format!("{out}{add}{GUIDE}"))
            }
            "item" => {
                let Some(i)=self.selected else{return};
                let t=&s.items[i];
                let info=if t.kind==POWER{power_fields(i,t)+GUIDE}else{String::new()};
                let size=dims("dim",t.dims);
                let weight=field("grams","무게",t.grams,1000,"kg");
                let direction=orientation(t);
                let actions=row(&btn("rotate","turn","회전",""),&btn(&format!("del{i}"),"x","삭제","bad"));
                (NAMES[t.kind],format!("{size}{weight}<p id=orientation>{direction}</p>{info}{actions}"))
            }
            "share"=>{
                let copy=btn("copy","share","주소 복사","primary");
                ("공유 링크",format!("<p>주소에 현재 설정, 물품 배치와 스냅샷 A가 포함됩니다.</p>
                  <input readonly id=link aria-label='공유 주소'><p>{copy}</p>"))
            }
            _ => ("사용 안내", "<p>가방 본체를 길이 · 폭 · 두께 순으로 입력하세요. 확장 시 폭이 4 cm 늘고 바퀴·손잡이를 포함하면 외부 길이에만 3 cm를 더해요.</p>
                <p>점선은 반입 규격이며 초과 부분은 빨간색입니다. 세 변 합 기준은 같은 비율로 환산해 표시합니다.</p>
                <p>물품을 누르면 수정·회전할 수 있어요. 위에서 가로·세로, 옆에서 높이를 드래그하세요. 겹치거나 벗어나는 이동은 차단합니다. 크기 변경과 물품 추가 시 자동으로 재배치해요.</p>
                <p>판정은 배터리, 크기, 무게, 미배치 순입니다. 남은 공간은 본체 직육면체에서 배치된 물품만 뺀 근사치입니다. 자동 배치는 최적해를 보장하지 않아요.</p>
                <small>일반 기준 추정치 · 탑승 전 항공사 규정 확인</small>".into()),
        };
        html(
            "modal",
            &format!(
                "{}<div class=content>{body}</div>{}",
                row(&format!("<h2>{heading}</h2>"), &tool("close", "x", "닫기")),
                btn("close", "", "완료", "done primary")
            ),
        );
        if self.panel == "share" {
            let link: HtmlInputElement = el("link").unchecked_into();
            link.set_value(&win().location().href().unwrap_or_default());
            link.select()
        }
    }
    fn sync(&self) {
        let _ = win().history().unwrap().replace_state_with_url(
            &JsValue::NULL,
            "",
            Some(&self.state.hash()),
        );
    }
    fn zoom(&mut self, f: f32) {
        self.scene.camera.zoom = (self.scene.camera.zoom * f).clamp(0.4, 3.);
        self.draw()
    }
    fn click(&mut self, k: &str) {
        self.drag = None;
        let s = &mut self.state;
        match k {
            "close" => {
                modal().close();
                return;
            }
            "share" => {
                self.sync();
                self.open("share");
                return;
            }
            "copy" => {
                let link: HtmlInputElement = el("link").unchecked_into();
                link.select();
                if win().is_secure_context() {
                    let promise = win().navigator().clipboard().write_text(&link.value());
                    wasm_bindgen_futures::spawn_local(async move {
                        if wasm_bindgen_futures::JsFuture::from(promise).await.is_ok() {
                            toast("주소를 복사했어요.")
                        } else {
                            toast("선택한 주소를 직접 복사하세요.")
                        }
                    })
                } else {
                    toast("선택한 주소를 복사하세요.")
                }
                return;
            }
            "save" => {
                s.snapshot = Some(s.items.clone());
                toast("스냅샷 A를 저장했어요.")
            }
            "expand" => {
                s.expanded = !s.expanded;
                s.pack()
            }
            "wheels" => s.wheels = !s.wheels,
            "restore" => s.set_rule(s.rule),
            "pack" => {
                s.pack();
                self.selected = None;
                modal().close();
                toast("물품을 다시 배치했어요.")
            }
            "rotate" => {
                if let Some(i) = self.selected {
                    if !s.rotate(i) {
                        toast("회전할 공간이나 다른 방향이 없어요.")
                    }
                }
            }
            "clear" => self.selected = None,
            "reset" => self.scene.reset(),
            "plus" => {
                self.zoom(1.15);
                return;
            }
            "minus" => {
                self.zoom(1. / 1.15);
                return;
            }
            "top" => self.scene.camera.view = View::Top,
            "side" => self.scene.camera.view = View::Side,
            "orbit" => self.scene.camera.view = View::Orbit,
            _ if k.starts_with("add") => {
                if s.items.len() >= MAX_ITEMS {
                    toast("물품은 최대 32개까지 추가할 수 있어요.");
                    return;
                }
                let i = k[3..].parse::<usize>().unwrap();
                s.items.push(Item::new(i));
                s.pack();
                self.selected = Some(s.items.len() - 1);
                if i == 7 || i == POWER {
                    self.open("item")
                }
            }
            _ if k.starts_with("del") => {
                s.items.remove(k[3..].parse::<usize>().unwrap());
                self.selected = None;
                if self.panel == "item" {
                    modal().close()
                }
            }
            _ if k.starts_with("item") && k != "items" => {
                self.selected = k[4..].parse().ok();
                self.open("item")
            }
            _ => {
                self.open(k);
                return;
            }
        }
        self.sync();
        self.render()
    }
    fn change(&mut self, target: Element, commit: bool) {
        let Some(k) = target.get_attribute("data-key") else {
            return;
        };
        let s = &mut self.state;
        if let Some(select) = target.dyn_ref::<HtmlSelectElement>() {
            if !commit {
                return;
            }
            let i = select.selected_index() as usize;
            if k == "bag" {
                s.set_bag(i)
            } else {
                s.set_rule(i)
            }
        } else {
            let input: HtmlInputElement = target.unchecked_into();
            let key = k.trim_end_matches(|c: char| c.is_ascii_digit());
            let i = k[key.len()..].parse::<usize>().unwrap_or(0);
            let (v, scale, min, max) = match key {
                "tare" => (&mut s.tare, 1000, 0, 100000),
                "cap" => (&mut s.cap, 1000, 0, 100000),
                "body" => (&mut s.body[i], 10, 10, 2000),
                "dim" => (&mut s.items[self.selected.unwrap()].dims[i], 10, 10, 2000),
                "limit" => (&mut s.limits[i], 10, 10, 2000),
                "total" => (&mut s.total, 10, 10, 6000),
                "grams" => (&mut s.items[self.selected.unwrap()].grams, 1000, 0, 100000),
                "mah" => (&mut s.items[i].mah, 1, 1, 1000000),
                "cv" => (&mut s.items[i].cv, 100, 1, 10000),
                _ => return,
            };
            if let Some(n) = number(&input.value(), scale, min, max) {
                *v = n
            } else {
                if !commit {
                    return;
                }
                input.set_value(&num(*v, scale));
                self.sync();
                toast(&format!(
                    "입력 범위 {} ~ {} · 간격 {}",
                    num(min, scale),
                    num(max, scale),
                    num(1, scale)
                ));
                return;
            }
            if key == "body" || key == "dim" {
                s.pack()
            }
            // Keep the editing controls mounted across typing, blur and focus changes.
            let doc = win().document().unwrap();
            let scratch = doc.create_element("div").unwrap();
            scratch.set_inner_html(&(settings(s) + &battery(s)));
            for selector in [
                ".config .bar small",
                ".rules p",
                ".rules select",
                ".battery",
            ] {
                let fresh = scratch.query_selector(selector).unwrap().unwrap();
                for parent in ["settings", "modal"] {
                    if let Some(old) = el(parent).query_selector(selector).unwrap() {
                        old.set_inner_html(&fresh.inner_html())
                    }
                }
            }
            if key == "mah" || key == "cv" {
                scratch.set_inner_html(&power_fields(i, &s.items[i]));
                let result = scratch.query_selector(".result").unwrap().unwrap();
                if let Some(old) = input
                    .closest(".fields")
                    .unwrap()
                    .and_then(|e| e.next_element_sibling())
                {
                    old.set_class_name(&result.class_name());
                    old.set_inner_html(&result.inner_html())
                }
            }
            if key == "dim" {
                let t = &s.items[self.selected.unwrap()];
                el("orientation").set_text_content(Some(&orientation(t)))
            }
            html("status", &verdict(s));
            html("metrics", &metrics(s));
            self.item_list();
            self.draw();
            if commit {
                self.sync()
            }
            return;
        }
        self.sync();
        self.render();
    }
    fn pointer(&mut self, e: &PointerEvent) {
        let x = e.offset_x() as f32;
        let y = e.offset_y() as f32;
        match e.type_().as_str() {
            "pointerdown" => {
                let _ = el("overlay").set_pointer_capture(e.pointer_id());
                self.selected = self.scene.hit(&self.state, x, y);
                self.drag = Some(Drag {
                    from: [x, y],
                    angles: [self.scene.camera.yaw, self.scene.camera.pitch],
                    item: self
                        .selected
                        .and_then(|i| Some((i, self.state.items[i].pos?))),
                });
                self.controls();
                self.item_list();
                self.draw()
            }
            "pointermove" => {
                if let Some(d) = self.drag {
                    if let Some((i, p)) = d.item {
                        if !self.scene.drag(&mut self.state, i, p, d.from, [x, y]) {
                            return;
                        }
                    } else if self.scene.camera.view == View::Orbit {
                        self.scene.camera.yaw = d.angles[0] + (x - d.from[0]) * 0.009;
                        self.scene.camera.pitch =
                            (d.angles[1] + (y - d.from[1]) * 0.008).clamp(0.18, 1.55)
                    }
                    self.draw()
                }
            }
            _ => {
                self.drag = None;
                self.sync()
            }
        }
    }
}
fn toast(t: &str) {
    let id = if modal().open() { "notice" } else { "toast" };
    if id == "notice" && win().document().unwrap().get_element_by_id(id).is_none() {
        let _ = modal().insert_adjacent_html("afterbegin", "<div id=notice role=status></div>");
    }
    el(id).set_text_content(Some(t));
    let cb = Closure::once_into_js(move || {
        if let Some(n) = win().document().unwrap().get_element_by_id(id) {
            n.set_text_content(None)
        }
    });
    let _ = win().set_timeout_with_callback_and_timeout_and_arguments_0(cb.unchecked_ref(), 2600);
}
pub fn start() {
    let state = State::decode(&win().location().hash().unwrap_or_default()).unwrap_or_default();
    let scene = Scene::new(el("gl").unchecked_into(), el("overlay").unchecked_into());
    let app = Rc::new(RefCell::new(App {
        state,
        scene,
        selected: None,
        drag: None,
        panel: String::new(),
    }));
    app.borrow_mut().render();
    for event in [
        "click",
        "input",
        "change",
        "pointerdown",
        "pointermove",
        "pointerup",
        "pointercancel",
        "wheel",
        "resize",
        "hashchange",
        "webglcontextlost",
    ] {
        let app = app.clone();
        let cb = Closure::wrap(Box::new(move |e: Event| {
            let Ok(mut a) = app.try_borrow_mut() else {
                return;
            };
            match event {
                "click" => {
                    if let Some(b) = e
                        .target()
                        .and_then(|t| t.dyn_into::<Element>().ok())
                        .and_then(|t| t.closest("[data-act]").ok().flatten())
                    {
                        a.click(&b.get_attribute("data-act").unwrap())
                    }
                }
                "input" | "change" => {
                    a.change(e.target().unwrap().unchecked_into(), event == "change")
                }
                "resize" => a.draw(),
                "hashchange" => {
                    modal().close();
                    a.selected = None;
                    a.drag = None;
                    a.state = State::decode(&win().location().hash().unwrap_or_default())
                        .unwrap_or_default();
                    a.render()
                }
                "webglcontextlost" => {
                    a.scene.reset();
                    a.render()
                }
                "wheel" => {
                    e.prevent_default();
                    a.zoom(if e.unchecked_ref::<WheelEvent>().delta_y() < 0. {
                        1.1
                    } else {
                        1. / 1.1
                    })
                }
                _ => a.pointer(e.unchecked_ref()),
            }
        }) as Box<dyn FnMut(Event)>);
        let target: web_sys::EventTarget = match event {
            "webglcontextlost" => el("gl").into(),
            "pointerdown" | "pointermove" | "pointerup" | "pointercancel" | "wheel" => {
                el("overlay").into()
            }
            _ => win().into(),
        };
        target
            .add_event_listener_with_callback(event, cb.as_ref().unchecked_ref())
            .unwrap();
        cb.forget()
    }
}
