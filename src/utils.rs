use url::Url;

pub const NEW_TAB_URL: &str = "luma://newtab";

pub fn is_http_url(value: &str) -> bool {
    Url::parse(value)
        .map(|url| matches!(url.scheme(), "http" | "https"))
        .unwrap_or(false)
}

pub fn is_safe_navigation(value: String) -> bool {
    if value == NEW_TAB_URL || value == "about:blank" {
        return true;
    }

    Url::parse(&value)
        .map(|url| {
            matches!(url.scheme(), "http" | "https")
                || (url.scheme() == "tauri"
                    && matches!(url.host_str(), Some("localhost" | "tauri.localhost")))
        })
        .unwrap_or(false)
}

pub fn resolve_address(input: &str, provider: &str) -> String {
    let value = input.trim();
    if value.is_empty() {
        return NEW_TAB_URL.to_owned();
    }

    if value == NEW_TAB_URL || value == "about:blank" {
        return value.to_owned();
    }

    if let Ok(url) = Url::parse(value) {
        if matches!(url.scheme(), "http" | "https") {
            return url.to_string();
        }
    }

    let first_segment = value.split('/').next().unwrap_or(value);
    let looks_like_host = !value.chars().any(char::is_whitespace)
        && (first_segment.contains('.')
            || first_segment == "localhost"
            || first_segment.starts_with("localhost:")
            || first_segment.parse::<std::net::IpAddr>().is_ok());

    if looks_like_host {
        let candidate = format!("https://{value}");
        if let Ok(url) = Url::parse(&candidate) {
            if matches!(url.scheme(), "http" | "https") {
                return url.to_string();
            }
        }
    }

    let query = url::form_urlencoded::Serializer::new(String::new())
        .append_pair("q", value)
        .finish();

    let search_url = match provider {
        "google" => "https://www.google.com/search",
        "bing" => "https://www.bing.com/search",
        _ => "https://duckduckgo.com/",
    };

    format!("{search_url}?{query}")
}

#[cfg(test)]
mod tests {
    use super::{is_safe_navigation, resolve_address, NEW_TAB_URL};

    #[test]
    fn resolves_domains_to_https() {
        assert_eq!(resolve_address("example.com", "duckduckgo"), "https://example.com/");
    }

    #[test]
    fn resolves_search_terms_to_selected_provider() {
        assert_eq!(
            resolve_address("rust browser", "duckduckgo"),
            "https://duckduckgo.com/?q=rust+browser"
        );
        assert_eq!(
            resolve_address("rust browser", "google"),
            "https://www.google.com/search?q=rust+browser"
        );
    }

    #[test]
    fn accepts_the_internal_new_tab_and_blocks_unsafe_schemes() {
        assert_eq!(resolve_address("", "duckduckgo"), NEW_TAB_URL);
        assert!(is_safe_navigation(NEW_TAB_URL.to_owned()));
        assert!(!is_safe_navigation("javascript:alert(1)".to_owned()));
        assert!(!is_safe_navigation("file:///C:/Windows/win.ini".to_owned()));
        assert!(is_safe_navigation("https://example.com/".to_owned()));
    }
}
