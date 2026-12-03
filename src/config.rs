use laravel::config::Section;

/// The package's settings, read from the `SZAMLAZZHU_*` environment variables.
///
/// An application changes single fields in its `with_config` callback, which runs after the
/// provider has read the environment.
#[derive(Debug, Clone, Section)]
#[non_exhaustive]
pub struct SzamlazzhuConfig {
    /// The address of the Számla Agent endpoint that API calls are sent to.
    #[env("SZAMLAZZHU_API_URL", default = "https://www.szamlazz.hu/szamla/")]
    pub api_url: String,
}
