use crate::token::Token;

mod request {
    macro_rules! request {
        ($name:ident, $path:expr, $kind:expr) => {
            pub struct $name<'a> {
                req: crate::Request<'a>,
            }

            paste::paste! {
                impl <'a> crate::Request<'a> {
                    pub fn [<into_ $name:snake>](self) -> $name<'a> {
                        $name {
                            req: self,
                        }
                    }
                }
            }

            impl<'a> $name<'a> {
                #[cfg(feature = "blocking")]
                pub fn request_response(
                    self,
                    client: &nyquest::BlockingClient,
                ) -> Result<nyquest::blocking::Response, nyquest::Error> {
                    let $name {
                        req:
                            crate::Request {
                                time,
                                token,
                                endpoint,
                            },
                    } = self;

                    let mut url = format!("{endpoint}{}", $path);
                    if let Some(time) = time {
                        let epoch_millis = time
                            .duration_since(std::time::UNIX_EPOCH)
                            .unwrap()
                            .as_millis();
                        let query = format!("?_={epoch_millis}");
                        url.push_str(&query);
                    }

                    println!("url: {url}");

                    let t = token.to_owned();
                    let req = ($kind)(url).with_header("Cookie", t);

                    client.request(req)
                }

                #[cfg(feature = "async")]
                pub fn request_response(
                    self,
                    client: &nyquest::AsyncClient,
                ) -> Result<nyquest::blocking::Response, nyquest::Error> {
                    let $name {
                        req:
                            Request {
                                time,
                                token,
                                endpoint,
                            },
                    } = self;

                    let mut url = format!("{endpoint}{}", $path);
                    if let Some(time) = time {
                        let epoch_millis = time
                            .duration_since(std::time::UNIX_EPOCH)
                            .unwrap()
                            .as_millis();
                        let query = format!("?_={epoch_millis}");
                        url.push_str(&query);
                    }

                    println!("url: {url}");

                    let t = token.to_owned();
                    let req = ($kind)(url).with_header("Cookie", t);

                    client.request(req).await
                }
            }
        };
        ($name:ident, $path:expr, $kind:expr, $res:ty) => {
            impl<'a> $name<'a> {
                #[cfg(feature = "blocking")]
                pub fn request(
                    self,
                    client: &nyquest::BlockingClient,
                ) -> Result<$res, nyquest::Error> {
                    let res = self.request_response(client)?;

                    res.json::<$res>()
                }

                #[cfg(feature = "async")]
                pub async fn request(
                    self,
                    client: &nyquest::AsyncClient,
                ) -> Result<$res, nyquest::Error> {
                    let res = self.request_response(client).await?;

                    res.json::<$res>()
                }
            }
            request::request!($name, $path, $kind);
        };
    }

    pub(crate) use request;
}

pub(crate) use request::request;

pub struct Request<'a> {
    pub(crate) time: Option<std::time::SystemTime>,
    pub(crate) token: &'a str,
    pub(crate) endpoint: &'a str,
}

impl<'a> Request<'a> {
    pub fn new_now(token: &'a Token, endpoint: &'a str) -> Self {
        Self::with_time(token, endpoint, std::time::SystemTime::now())
    }

    pub fn with_time(
        Token(token): &'a Token,
        endpoint: &'a str,
        time: std::time::SystemTime,
    ) -> Self {
        Self {
            time: Some(time),
            token,
            endpoint,
        }
    }

    pub fn new(Token(token): &'a Token, endpoint: &'a str) -> Self {
        Self {
            token,
            endpoint,
            time: None,
        }
    }
}
