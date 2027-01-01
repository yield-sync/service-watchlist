mod migration;

use sqlx::mysql::{ MySqlConnectOptions, MySqlConnection };
use sqlx::{ ConnectOptions, Connection, MySqlPool };


/// Tables other services own that this service's tables point at
const REQUIRED_TABLES: [&str; 2] = [
	"asset",
	"user",
];

/**
* Creates the database named in the URL if it doesn't exist yet. Connects through information_schema first, since the
* named database can't be connected to before it exists.
*/
pub async fn create_database(options: &MySqlConnectOptions) -> Result<(), Box<dyn std::error::Error>>
{
	let name: &str = options.get_database().ok_or("Database URL has no database name")?;

	let mut connection: MySqlConnection = options.clone().database("information_schema").connect().await?;

	sqlx::query(&format!("CREATE DATABASE IF NOT EXISTS `{}`", name.replace('`', "``"))).execute(
		&mut connection
	).await?;

	connection.close().await?;

	Ok(())
}

/**
* Creates this service's tables (migrations run once each).
*/
pub async fn prepare(db: &MySqlPool) -> Result<(), Box<dyn std::error::Error>>
{
	let found: Vec<(String,)> = sqlx::query_as(
		"SELECT table_name FROM information_schema.tables WHERE table_schema = DATABASE()"
	).fetch_all(
		db
	).await?;

	let missing: Vec<&str> = REQUIRED_TABLES.iter().copied().filter(
		|required| !found.iter().any(|(table,)| table == required)
	).collect();

	if !missing.is_empty()
	{
		return Err(format!("Missing tables {:?}. Start the services that own them first.", missing).into());
	}

	sqlx::query(
		r#"
			CREATE TABLE IF NOT EXISTS service_watchlist_schema_migration (
				name VARCHAR(255) NOT NULL PRIMARY KEY,
				applied_at DATETIME NOT NULL DEFAULT CURRENT_TIMESTAMP
			)
		"#
	).execute(
		db
	).await?;

	let applied: Vec<(String,)> = sqlx::query_as("SELECT name FROM service_watchlist_schema_migration").fetch_all(
		db
	).await?;

	for (name, statements) in migration::MIGRATIONS
	{
		if applied.iter().any(|(applied_name,)| applied_name == name)
		{
			continue;
		}

		println!("Applying migration {}..", name);

		for statement in statements.iter()
		{
			sqlx::raw_sql(statement).execute(db).await.map_err(|e| format!("Migration {} failed: {}", name, e))?;
		}

		sqlx::query("INSERT INTO service_watchlist_schema_migration (name) VALUES (?)").bind(name).execute(db).await?;
	}

	Ok(())
}


#[cfg(test)]
mod tests
{
	use std::env;

	use dotenvy::dotenv;

	use super::*;


	/**
	* In production the tables and their rows already exist (service-portfolio made them)
	*/
	#[tokio::test]
	#[ignore]
	async fn taking_over_existing_tables_keeps_their_rows()
	{
		dotenv().ok();

		let db: MySqlPool = MySqlPool::connect(&env::var("APP__DATABASE__URL").unwrap()).await.unwrap();

		prepare(&db).await.unwrap();

		sqlx::query("DELETE FROM user WHERE email = 'watchlist-schema-test@example.com'").execute(&db).await.unwrap();

		let user_id: u64 = sqlx::query(
			"INSERT INTO user (email, password) VALUES ('watchlist-schema-test@example.com', 'x')"
		).execute(
			&db
		).await.unwrap().last_insert_id();

		sqlx::query("INSERT INTO watchlist (user_id, name) VALUES (?, 'Kept')").bind(
			user_id
		).execute(
			&db
		).await.unwrap();
		sqlx::query("DELETE FROM service_watchlist_schema_migration").execute(&db).await.unwrap();

		prepare(&db).await.unwrap();

		let (count,): (i64,) = sqlx::query_as("SELECT COUNT(*) FROM watchlist WHERE user_id = ?").bind(
			user_id
		).fetch_one(
			&db
		).await.unwrap();

		sqlx::query("DELETE FROM user WHERE id = ?").bind(user_id).execute(&db).await.unwrap();

		assert_eq!(count, 1);
	}
}
