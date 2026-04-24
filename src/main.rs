fn greeting(name: Option<&str>) -> String {
    match name {
        Some(name) if !name.trim().is_empty() => {
            format!("Hello, {name}! Welcome to the BDK competency test app.")
        }
        _ => "Hello from the BDK competency test app!".to_string(),
    }
}

fn main() {
    let name = std::env::args().nth(1);
    println!("{}", greeting(name.as_deref()));
}

#[cfg(test)]
mod tests {
    use super::greeting;

    #[test]
    fn defaults_when_name_is_missing() {
        assert_eq!(greeting(None), "Hello from the BDK competency test app!");
    }

    #[test]
    fn personalizes_when_name_is_present() {
        assert_eq!(
            greeting(Some("BDK")),
            "Hello, BDK! Welcome to the BDK competency test app."
        );
    }
}
