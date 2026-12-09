use obscura_net::CookieInfo;

/// Heuristic: page HTML still looks like an active Cloudflare interstitial.
pub fn is_cloudflare_challenge(html: &str) -> bool {
    let lower = html.to_lowercase();
    lower.contains("checking your browser")
        || lower.contains("just a moment")
        || lower.contains("cf-browser-verification")
        // Interstitial-only markers, as in FlareSolverr's CHALLENGE_SELECTORS. Not the Turnstile
        // script or __CF$cv$params: normal pages embed widgets and CF injects that on every page.
        || lower.contains("id=\"challenge-spinner\"")
        || lower.contains("id=\"cf-please-wait\"")
        || lower.contains("id=\"cf-challenge-running\"")
        || lower.contains("id=\"turnstile-wrapper\"")
        || lower.contains("id=\"trk_jschal_js\"")
}

pub fn has_cf_clearance(cookies: &[CookieInfo]) -> bool {
    cookies
        .iter()
        .any(|c| c.name == "cf_clearance" && !c.value.is_empty())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn detects_interstitial_title() {
        assert!(is_cloudflare_challenge(
            "<html><title>Just a moment...</title></html>"
        ));
    }

    #[test]
    fn ignores_embedded_turnstile_and_cf_beacon() {
        // nowsecure.nl (2026-12): real page with a Turnstile form widget and CF's injected script.
        assert!(!is_cloudflare_challenge(
            r#"<html><title>nowsecure.nl</title><script src="https://challenges.cloudflare.com/turnstile/v0/api.js"></script><div class="cf-turnstile"></div><script>window.__CF$cv$params={r:'1'};var s=document.createElement('script');s.src='/cdn-cgi/challenge-platform/scripts/jsd/main.js';</script></html>"#
        ));
    }

    #[test]
    fn detects_turnstile_interstitial_markup() {
        assert!(is_cloudflare_challenge(r#"<div id="turnstile-wrapper"></div>"#));
    }

    #[test]
    fn cf_clearance_present() {
        assert!(has_cf_clearance(&[CookieInfo {
            name: "cf_clearance".into(),
            value: "abc".into(),
            domain: ".example.com".into(),
            path: "/".into(),
            secure: true,
            http_only: true,
            same_site: String::new(),
            expires: None,
        }]));
    }
}
