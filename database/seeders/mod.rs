use laravel::db::seeder;

mod demo;

pub use demo::demo;

#[seeder(default, without_events)]
pub async fn database() -> laravel::Result<()> {
    demo().await
}
