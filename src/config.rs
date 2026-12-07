// from pydantic import BaseModel
// from pydantic_settings import BaseSettings, SettingsConfigDict

pub struct AppSettings {
    // base_url: Option<String>,
    pub root_path: String,
    pub template_directory: String,
}

impl Default for AppSettings {
    fn default() -> Self {
        Self {
            // base_url: None,
            root_path: String::from("/ws/fsvreader"),
            template_directory: "templates".into(),
        }
    }
}

pub struct Settings {
    pub app: AppSettings,
}
impl Settings {
    pub fn from_env() -> Self {
        // model_config = SettingsConfigDict(
        //     env_file=".env",
        //     extra="ignore",
        //     env_nested_delimiter="__",
        //     env_prefix="FSVREADER__",
        // )
        Self {
            app: AppSettings::default(),
        }
    }
}
