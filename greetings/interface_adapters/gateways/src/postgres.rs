use greeting_boundaries::output_boundary::GreetingItem;
use greeting_boundaries::{BoxFuture, GreetingGateway, GreetingGatewayError};
use sqlx::PgPool;

pub struct PostgresGreetingGateway {
    pool: PgPool,
}

impl PostgresGreetingGateway {
    pub async fn connect(database_url: &str) -> Result<Self, GreetingGatewayError> {
        let pool = PgPool::connect(database_url)
            .await
            .map_err(|_| GreetingGatewayError("could not connect to the greetings database"))?;
        sqlx::migrate!("./migrations/greetings")
            .run(&pool)
            .await
            .map_err(|_| GreetingGatewayError("could not migrate the greetings database"))?;
        Ok(Self { pool })
    }
}

impl GreetingGateway for PostgresGreetingGateway {
    fn list_greetings(&self) -> BoxFuture<'_, Result<Vec<GreetingItem>, GreetingGatewayError>> {
        Box::pin(async {
            let rows =
                sqlx::query_as::<_, (i64, String)>("SELECT id, message FROM greetings ORDER BY id")
                    .fetch_all(&self.pool)
                    .await
                    .map_err(|_| GreetingGatewayError("could not read greetings"))?;
            rows.into_iter()
                .map(|(identifier, message)| {
                    u64::try_from(identifier)
                        .map(|identifier| GreetingItem {
                            identifier,
                            message,
                        })
                        .map_err(|_| GreetingGatewayError("invalid stored greeting identifier"))
                })
                .collect()
        })
    }
}
