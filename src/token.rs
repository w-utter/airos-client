#[derive(Debug)]
pub struct Token(pub(crate) String);

pub struct Login<'a> {
    username: &'a str,
    password: &'a str,
}

impl<'a> Login<'a> {
    #[cfg(feature = "blocking")]
    pub fn request(
        self,
        endpoint: &str,
        client: &nyquest::BlockingClient,
    ) -> Result<Token, nyquest::Error> {
        let Self { username, password } = self;

        let url = format!("{endpoint}/api/auth");
        let req = nyquest::blocking::Request::post(url).with_body(nyquest::blocking::Body::form([
            ("username".into(), username.to_string().into()),
            ("password".into(), password.to_string().into()),
        ]));

        let response = client.request(req)?;

        let cookies = response.get_header("Set-Cookie")?;
        filter_token(cookies)
    }

    #[cfg(feature = "async")]
    pub fn request(
        self,
        endpoint: &str,
        client: &nyquest::AsyncClient,
    ) -> Result<Token, nyquest::Error> {
        let Self { username, password } = self;

        let url = format!("{endpoint}/api/auth");
        let req = nyquest::blocking::Request::post(url).with_body(nyquest::blocking::Body::form([
            ("username".into(), username.to_string().into()),
            ("password".into(), password.to_string().into()),
        ]));

        let response = client.request(req).await?;

        let cookies = response.get_header("Set-Cookie").await?;
        filter_token(cookies)
    }
}

fn filter_token(cookies: Vec<String>) -> Result<Token, nyquest::Error> {
    const NEEDLE: &str = "AIROS";
    cookies
        .into_iter()
        .find(|cookie| cookie.contains(NEEDLE))
        .map(|tokens: String| {
            tokens.split(';').find_map(|token| {
                if token.starts_with(NEEDLE) {
                    Some(Token(token.trim().to_owned()))
                } else {
                    None
                }
            })
        })
        .flatten()
        .ok_or(nyquest::Error::Io(std::io::Error::new(
            std::io::ErrorKind::Other,
            "no cookie during login",
        )))
}

#[cfg(feature = "blocking")]
pub fn login(
    endpoint: &str,
    username: &str,
    password: &str,
    client: &nyquest::BlockingClient,
) -> Result<Token, nyquest::Error> {
    Login { username, password }.request(endpoint, client)
}

#[cfg(feature = "async")]
pub async fn login(
    endpoint: &str,
    username: &str,
    password: &str,
    client: &nyquest::BlockingClient,
) -> Result<Token, nyquest::Error> {
    Login { username, password }.request(endpoint, client).await
}
