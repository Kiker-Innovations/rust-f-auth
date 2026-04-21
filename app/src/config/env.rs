use std::env;

pub struct AwsConfig {
    pub secrets_name: String,
}

pub struct MongodbConfig {
    pub database: String,
    pub collections: CollectionsConfig,
}

pub struct CollectionsConfig {
    pub residents: String,
    pub concierges: String,
    pub admins: String,
    pub apartments: String,
    pub buildings: String,
    pub seasons: String,
    pub building_pages: String,
    pub pages: String,
    pub modules: String,
    pub role_plan_modules: String,
}

pub struct AppConfig {
    pub environment: String,
    pub aws: AwsConfig,
    pub mongodb: MongodbConfig,
}

impl AppConfig {
    pub fn load() -> Self {
        let environment = env::var("APP_ENVIRONMENT").unwrap_or_else(|_| "hml".to_string());
        let secrets_name = env::var("AWS_SECRETS_NAME")
            .unwrap_or_else(|_| format!("coliseu/{}/app", environment));

        let database = env::var("MONGODB_DATABASE")
            .unwrap_or_else(|_| format!("coliseu-{}", environment));

        AppConfig {
            environment,
            aws: AwsConfig { secrets_name },
            mongodb: MongodbConfig {
                database,
                collections: CollectionsConfig {
                    residents: env::var("MONGODB_COLLECTION_RESIDENTS")
                        .unwrap_or_else(|_| "residents".to_string()),
                    concierges: env::var("MONGODB_COLLECTION_CONCIERGES")
                        .unwrap_or_else(|_| "concierges".to_string()),
                    admins: env::var("MONGODB_COLLECTION_ADMINS")
                        .unwrap_or_else(|_| "admins".to_string()),
                    apartments: env::var("MONGODB_COLLECTION_APARTMENTS")
                        .unwrap_or_else(|_| "apartments".to_string()),
                    buildings: env::var("MONGODB_COLLECTION_BUILDINGS")
                        .unwrap_or_else(|_| "buildings".to_string()),
                    seasons: env::var("MONGODB_COLLECTION_SEASONS")
                        .unwrap_or_else(|_| "seasons".to_string()),
                    building_pages: env::var("MONGODB_COLLECTION_BUILDING_PAGES")
                        .unwrap_or_else(|_| "building_pages".to_string()),
                    pages: env::var("MONGODB_COLLECTION_PAGES")
                        .unwrap_or_else(|_| "pages".to_string()),
                    modules: env::var("MONGODB_COLLECTION_MODULES")
                        .unwrap_or_else(|_| "modules".to_string()),
                    role_plan_modules: env::var("MONGODB_COLLECTION_ROLE_PLAN_MODULES")
                        .unwrap_or_else(|_| "role_plan_modules".to_string()),
                },
            },
        }
    }
}
