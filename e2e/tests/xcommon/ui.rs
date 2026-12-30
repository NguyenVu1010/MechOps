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
    /// Dòng của bản được bật có dấu "Đang dùng" sau khi bấm.
    pub badge: bool,
    /// Tên các dòng khác vẫn mang dấu "Đang dùng" (phải rỗng).
    pub other_badges: Vec<String>,
    /// Chữ của lựa chọn đang chọn ở `/map` ("Chọn bản đồ") sau khi bật.
    pub map_selected: String,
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

/// Đăng nhập admin, vào Settings, bấm "Dùng bản đồ này" ở dòng `name`, đợi dấu "Đang dùng", rồi đọc
/// bản `/map` chọn sẵn. `others`: tên các bản còn lại, không được mang dấu "Đang dùng".
pub async fn activate_in_settings(
    webdriver: &str,
    dash: &str,
    email: &str,
    password: &str,
    name: &str,
    others: &[&str],
) -> Result<Activated, String> {
    let c = browser(webdriver).await?;
    let r = drive(&c, dash, email, password, name, others).await;
    let _ = c.close().await;
    r
}

async fn drive(
    c: &Client,
    dash: &str,
    email: &str,
    password: &str,
    name: &str,
    others: &[&str],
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

    c.goto(&format!("{dash}/settings"))
        .await
        .map_err(e("mở /settings"))?;
    let button = format!(
        "{}//button[normalize-space(.)='Dùng bản đồ này']",
        row(name)
    );
    let b = wait(
        &format!("nút 'Dùng bản đồ này' của {name}"),
        60.0,
        async || c.find(Locator::XPath(&button)).await.ok(),
    )
    .await?;
    let mut out = Activated {
        t_click: now(),
        ..Activated::default()
    };
    b.click().await.map_err(e("bấm 'Dùng bản đồ này'"))?;

    let badge = format!("{}//span[normalize-space(.)='Đang dùng']", row(name));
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
    for o in others {
        let other = format!("{}//span[normalize-space(.)='Đang dùng']", row(o));
        if c.find(Locator::XPath(&other)).await.is_ok() {
            out.other_badges.push((*o).to_string());
        }
    }

    c.goto(&format!("{dash}/map")).await.map_err(e("mở /map"))?;
    let js = r#"const s = document.querySelector('select[aria-label="Chọn bản đồ"]');
        return s && s.selectedOptions.length ? s.selectedOptions[0].textContent : null;"#;
    let picked = wait(&format!("/map chọn sẵn {name}"), 60.0, async || {
        let v = c.execute(js, vec![]).await.ok()?;
        v.as_str()
            .filter(|t| t.starts_with(&format!("{name} v")))
            .map(str::to_string)
    })
    .await;
    out.map_selected = match picked {
        Ok(t) => t,
        // Không chọn đúng bản: giữ chữ đang chọn (hoặc lý do) để assert in ra.
        Err(err) => match c.execute(js, vec![]).await {
            Ok(Value::String(t)) => t,
            _ => format!("({err})"),
        },
    };
    Ok(out)
}
