use airos_client::Request;
fn main() {
    nyquest_preset::register();

    let client = nyquest::ClientBuilder::default()
        .dangerously_ignore_certificate_errors()
        .build_blocking()
        .expect("Failed to build client");

    let username = "root";
    let password = "@urt2025";

    let endpoint = "https://192.168.1.20";

    let token = airos_client::login(endpoint, username, password, &client).unwrap();

    println!("token: {token:?}");

    let req = Request::new_now(&token, endpoint).into_am_data();
    let res = req.request(&client).unwrap();
    println!("{res:?}");
}
