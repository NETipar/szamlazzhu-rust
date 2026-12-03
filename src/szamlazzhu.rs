use crate::SzamlazzhuConfig;

/// The szamlazz.hu client, which handlers receive as `Inject<Szamlazzhu>`.
#[derive(Debug, Clone)]
pub struct Szamlazzhu {
    api_url: String,
}

impl Szamlazzhu {
    /// Builds a client from the package's settings.
    #[must_use]
    pub fn new(config: &SzamlazzhuConfig) -> Self {
        Self {
            api_url: config.api_url.clone(),
        }
    }

    /// The address of the Számla Agent endpoint the client sends its API calls to.
    #[must_use]
    pub fn api_url(&self) -> &str {
        &self.api_url
    }
}
