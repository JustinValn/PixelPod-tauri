use rand::distributions::Alphanumeric;
use rand::Rng;
use tiny_http::{Response, Server};
use url::Url;

const SCOPES: &str = "user-read-playback-state user-modify-playback-state user-read-currently-playing";

fn client_id() -> String {
    std::env::var("SPOTIFY_CLIENT_ID")
        .expect("SPOTIFY_CLIENT_ID must be set in .env")
}

fn client_secret() -> String {
    std::env::var("SPOTIFY_CLIENT_SECRET")
        .expect("SPOTIFY_CLIENT_SECRET must be set in .env")
}

fn redirect_uri() -> String {
    std::env::var("SPOTIFY_REDIRECT_URI")
        .expect("SPOTIFY_REDIRECT_URI must be set in .env")
}

fn generate_state() -> String {
    rand::thread_rng()
        .sample_iter(&Alphanumeric)
        .take(16)
        .map(char::from)
        .collect()
}

#[tauri::command]
pub async fn spotify_login() -> Result<String, String> {
    let expected_state = generate_state();

    // Build the Spotify authorize URL
    let auth_url = format!(
        "https://accounts.spotify.com/authorize?client_id={}&response_type=code&redirect_uri={}&scope={}&state={}",
        client_id(),
        urlencoding::encode(&redirect_uri()),
        urlencoding::encode(SCOPES),
        expected_state
    );

    // Open the user's system browser to the Spotify login page
    println!("AUTH URL: {}", auth_url);
    open::that(&auth_url).map_err(|e| format!("Failed to open browser: {e}"))?;

    // Spin up a temporary local server and block (on a separate thread)
    // until Spotify redirects back to it with a code
    let state_clone = expected_state.clone();
    let code = tokio::task::spawn_blocking(move || -> Result<String, String> {
        let server = Server::http("127.0.0.1:8888").map_err(|e| e.to_string())?;

        // Wait for exactly one request: the redirect from Spotify
        let request = server.recv().map_err(|e| e.to_string())?;

        let full_url = format!("http://127.0.0.1:8888{}", request.url());
        let parsed = Url::parse(&full_url).map_err(|e| e.to_string())?;

        let mut code = None;
        let mut returned_state = None;
        for (key, value) in parsed.query_pairs() {
            match key.as_ref() {
                "code" => code = Some(value.to_string()),
                "state" => returned_state = Some(value.to_string()),
                _ => {}
            }
        }

        // Respond to the browser so the user sees a confirmation page
        let response = Response::from_string(
            "<html><body><h2>Spotify connected! You can close this tab.</h2></body></html>",
        )
        .with_header("Content-Type: text/html".parse::<tiny_http::Header>().unwrap());
        let _ = request.respond(response);

        match (code, returned_state) {
            (Some(c), Some(s)) if s == state_clone => Ok(c),
            (Some(_), Some(_)) => Err("State mismatch - possible CSRF".to_string()),
            _ => Err("No code returned from Spotify".to_string()),
        }
    })
    .await
    .map_err(|e| e.to_string())??;

    Ok(code)
}