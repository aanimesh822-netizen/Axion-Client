pub const WINDOW_APP_ID: &str = "oneclient_app";
pub const WINDOW_TITLE: &str = "Axion Client";

// The updater feed and signing key belong to the Axion fork, not upstream
// OneClient. They are intentionally empty until the maintainer configures an
// Axion-owned signed update feed in the build environment.
pub const UPDATER_PUBKEY: &str = match option_env!("AXION_UPDATER_PUBKEY") {
    Some(value) => value,
    None => "",
};
pub const UPDATER_ENDPOINT: &str = match option_env!("AXION_UPDATER_ENDPOINT") {
    Some(value) => value,
    None => "",
};
pub const RELEASES_URL: &str = match option_env!("AXION_RELEASES_URL") {
    Some(value) => value,
    None => "https://github.com",
};
