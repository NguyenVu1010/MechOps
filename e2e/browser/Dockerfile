# AMP-05 (S0110): trình duyệt cho E2E giao diện theo ADR-0031 — Chromium headless + chromedriver của Debian,
# test (fantoccini, client WebDriver) gọi chromedriver qua mạng compose. Chỉ dùng trong e2e/.
FROM debian:bookworm-slim@sha256:8fc23199a66929a35c183c2592c022cd5a99f07fd512fc0e1b9cee4b7329fe2c
RUN apt-get update \
 && apt-get install -y --no-install-recommends chromium chromium-driver fonts-dejavu-core ca-certificates \
 && rm -rf /var/lib/apt/lists/* \
 && useradd --system --create-home --uid 10003 browser
USER browser
EXPOSE 4444
# Cho mọi IP trong mạng compose gọi (chỉ mạng nội bộ E2E, không publish cổng ra host).
CMD ["chromedriver", "--port=4444", "--allowed-ips=", "--allowed-origins=*"]
