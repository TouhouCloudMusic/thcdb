use std::time::Duration;

use fred::prelude::{
    ClientLike, Config, Error, PerformanceConfig, Pool as RedisPool,
};

#[derive(Clone)]
pub struct Pool {
    pub inner: RedisPool,
}

impl Pool {
    pub async fn init(url: &str) -> Self {
        let pool = Self::connect(url, 6).await.unwrap();
        let pong: String = pool.inner.ping(None).await.unwrap();
        log::info!(target: "infra.redis", pong = pong; "connected to redis");

        pool
    }

    pub(crate) async fn connect(url: &str, size: usize) -> Result<Self, Error> {
        let mut config = Config::from_url(url)?;
        config.fail_fast = true;

        let pool = RedisPool::new(
            config,
            PerformanceConfig {
                default_command_timeout: Duration::from_millis(500),
                ..Default::default()
            }
            .into(),
            None,
            None,
            size,
        )?;
        pool.init().await?;

        Ok(Self { inner: pool })
    }

    pub async fn quit(self) -> Result<(), Error> {
        self.inner.quit().await
    }

    pub fn pool(&self) -> RedisPool {
        self.inner.clone()
    }
}
