//! AMP-05 qua giao diện (S0110): trình duyệt thật (Chromium headless + chromedriver, fantoccini theo
//! ADR-0031) bấm "Dùng bản đồ này" trong Settings của dashboard thật.

use std::time::Duration;

use fantoccini::{Client, ClientBuilder, Locator};
use hyper_util::client::legacy::connect::HttpConnector;
use serde_json::{Value, json};

use super::now;

/// Kết quả bấm bật lại bản đồ trên dashboard.
#[derive(Debug, Default)]
pub struct Activated {
    /// Lúc bấm nút (giây unix), để đọc SSE và trạng thái robot từ đó.
    pub t_click: f64,
    /// Chữ ô "Chọn bản đồ" ở `/map` trước khi bấm, sau khi trang đã đọc bản đang dùng.
    pub map_before: String,
    /// Trước khi bấm: (bản đang dùng có dấu "Đang dùng", bản sắp bật có dấu).
    pub badges_before: (bool, bool),
    /// Sau khi bấm: dòng của bản được bật có dấu "Đang dùng".
    pub badge: bool,
    /// Sau khi bấm: bản cũ vẫn còn dấu "Đang dùng" (phải false).
    pub old_badge_after: bool,
    /// Chữ ô "Chọn bản đồ" ở chính tab `/map` mở từ trước (không tải lại) sau khi bấm: dashboard phải
    /// tự đổi theo SSE `active-map`.
    pub map_after: String,
}

/// Dòng bản đồ trong Settings › Bản đồ: chữ đầu dòng là `"<tên> v<version>"`.
fn row(name: &str) -> String {
    format!("//li[span[starts-with(normalize-space(.), '{name} v')]]")
}

/// Đợi tới khi `probe` trả `Some`, tối đa `secs` giây.
async fn wait<T, F, Fut>(what: &str, secs: f64, mut probe: F) -> Result<T, String>
where
    F: FnMut() -> Fut,
    Fut: Future<Output = Option<T>>,
{
    let t0 = now();
    loop {
        if let Some(v) = probe().await {
            return Ok(v);
        }
        if now() - t0 > secs {
            return Err(format!("giao diện: hết {secs} s chờ {what}"));
        }
        tokio::time::sleep(Duration::from_millis(500)).await;
    }
}

async fn browser(webdriver: &str) -> Result<Client, String> {
    let caps = json!({"goog:chromeOptions": {"args": [
        "--headless=new", "--no-sandbox", "--disable-dev-shm-usage", "--window-size=1440,900"
    ]}});
    let Value::Object(caps) = caps else {
        return Err("capabilities không phải object".into());
    };
    ClientBuilder::new(HttpConnector::new())
        .capabilities(caps)
        .connect(webdriver)
        .await
        .map_err(|e| format!("không mở được phiên WebDriver {webdriver}: {e}"))
}

/// Đăng nhập admin; mở `/map` và đợi nó hiện bản đang dùng `current`; mở Settings ở tab khác, bấm
/// "Dùng bản đồ này" ở dòng `name`, đợi dấu "Đang dùng"; quay lại tab `/map` (không tải lại) đợi nó tự
/// đổi sang `name`. `/map` mặc định chọn bản cũ nhất khi chưa biết bản đang dùng, nên phải thấy `current`
/// trước khi bấm thì việc đổi sau đó mới chứng minh dashboard theo bản đang dùng.
pub async fn activate_in_settings(
    webdriver: &str,
    dash: &str,
    email: &str,
    password: &str,
    name: &str,
    current: &str,
) -> Result<Activated, String> {
    let c = browser(webdriver).await?;
    let r = drive(&c, dash, email, password, name, current).await;
    let _ = c.close().await;
    r
}

const SELECTED_JS: &str = r#"const s = document.querySelector('select[aria-label="Chọn bản đồ"]');
    return s && s.selectedOptions.length ? s.selectedOptions[0].textContent : null;"#;

/// Đợi ô "Chọn bản đồ" chọn bản có chữ bắt đầu bằng `"<name> v"`; hết giờ thì trả chữ đang chọn.
async fn wait_selected(c: &Client, name: &str, secs: f64) -> String {
    let prefix = format!("{name} v");
    let got = wait(&format!("/map chọn {name}"), secs, async || {
        let v = c.execute(SELECTED_JS, vec![]).await.ok()?;
        v.as_str()
            .filter(|t| t.starts_with(&prefix))
            .map(str::to_string)
    })
    .await;
    match got {
        Ok(t) => t,
        Err(err) => match c.execute(SELECTED_JS, vec![]).await {
            Ok(Value::String(t)) => t,
            _ => format!("({err})"),
        },
    }
}

async fn has(c: &Client, xpath: &str) -> bool {
    c.find(Locator::XPath(xpath)).await.is_ok()
}

async fn drive(
    c: &Client,
    dash: &str,
    email: &str,
    password: &str,
    name: &str,
    current: &str,
) -> Result<Activated, String> {
    let e = |what: &'static str| move |err: fantoccini::error::CmdError| format!("{what}: {err}");
    c.goto(&format!("{dash}/login"))
        .await
        .map_err(e("mở /login"))?;
    let f = wait("ô Email", 60.0, async || {
        c.find(Locator::Css(r#"input[placeholder="Email"]"#))
            .await
            .ok()
    })
    .await?;
    f.send_keys(email).await.map_err(e("gõ email"))?;
    let f = c
        .find(Locator::Css(r#"input[placeholder="Mật khẩu"]"#))
        .await
        .map_err(e("ô Mật khẩu"))?;
    // U+E007: phím Enter theo WebDriver, gửi form đăng nhập.
    f.send_keys(&format!("{password}\u{E007}"))
        .await
        .map_err(e("gõ mật khẩu"))?;
    wait("đăng nhập xong", 30.0, async || {
        let u = c.current_url().await.ok()?;
        (!u.path().starts_with("/login")).then_some(())
    })
    .await?;

    let mut out = Activated::default();
    // Tab 1: /map, phải hiện bản đang dùng trước khi bấm.
    c.goto(&format!("{dash}/map")).await.map_err(e("mở /map"))?;
    let map_tab = c.window().await.map_err(e("tab /map"))?;
    out.map_before = wait_selected(c, current, 60.0).await;

    // Tab 2: Settings.
    let tab = c.new_window(true).await.map_err(e("mở tab mới"))?;
    c.switch_to_window(tab.handle)
        .await
        .map_err(e("sang tab Settings"))?;
    c.goto(&format!("{dash}/settings"))
        .await
        .map_err(e("mở /settings"))?;
    let badge_of = |m: &str| format!("{}//span[normalize-space(.)='Đang dùng']", row(m));
    let button = format!(
        "{}//button[normalize-space(.)='Dùng bản đồ này']",
        row(name)
    );
    // Trạng thái trước khi bấm hiện trên giao diện: bản đang dùng có dấu, nút của `name` có.
    let cur_badge = badge_of(current);
    let b = wait(
        &format!("dấu 'Đang dùng' ở {current} và nút của {name}"),
        60.0,
        async || {
            if !has(c, &cur_badge).await {
                return None;
            }
            c.find(Locator::XPath(&button)).await.ok()
        },
    )
    .await?;
    out.badges_before = (true, has(c, &badge_of(name)).await);
    out.t_click = now();
    b.click().await.map_err(e("bấm 'Dùng bản đồ này'"))?;

    let badge = badge_of(name);
    let error = "//*[starts-with(normalize-space(.), 'Không đổi được bản đồ đang dùng')]";
    out.badge = wait(
        &format!("dấu 'Đang dùng' ở {name}"),
        60.0,
        async || {
            if let Ok(el) = c.find(Locator::XPath(error)).await {
                let t = el.text().await.unwrap_or_default();
                return Some(Err(t));
            }
            c.find(Locator::XPath(&badge)).await.ok().map(|_| Ok(true))
        },
    )
    .await??;
    out.old_badge_after = has(c, &cur_badge).await;

    // Về tab /map cũ, không tải lại: dashboard phải tự đổi (SSE `active-map`).
    c.switch_to_window(map_tab)
        .await
        .map_err(e("về tab /map"))?;
    out.map_after = wait_selected(c, name, 60.0).await;
    Ok(out)
}
