use airos_client::Request;
fn main() {
    smol::block_on(async {
        nyquest_preset::register();

        let client = nyquest::ClientBuilder::default()
            .dangerously_ignore_certificate_errors()
            .build_async()
            .expect("Failed to build client");

        let username = "root";
        let password = "@urt2025";

        let endpoint = "https://192.168.1.20";

        let token = airos_client::login(endpoint, username, password, &client)
            .await
            .unwrap();

        println!("token: {token:?}");

        let req = Request::new_now(&token, endpoint).into_am_data();
        let res = req.request(&client).await.unwrap();
        println!("{res:?}");
    })
}
