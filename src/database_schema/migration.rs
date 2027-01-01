/**
* These tables were first created by service-portfolio, so on a database that has them this changes nothing and the
* rows stay where they are.
*/
static M0001_WATCHLISTS: &[&str] = &[
	r#"
		CREATE TABLE IF NOT EXISTS watchlist (
			user_id INT NOT NULL,
			FOREIGN KEY (user_id) REFERENCES user(id) ON DELETE CASCADE,

			id INT AUTO_INCREMENT PRIMARY KEY,

			name VARCHAR(255) NOT NULL,

			created DATETIME NOT NULL DEFAULT CURRENT_TIMESTAMP
		);
	"#,
	r#"
		CREATE TABLE IF NOT EXISTS watchlist_asset (
			watchlist_id INT NOT NULL,
			FOREIGN KEY (watchlist_id) REFERENCES watchlist(id) ON DELETE CASCADE,

			asset_id INT NOT NULL,
			FOREIGN KEY (asset_id) REFERENCES asset(id) ON DELETE CASCADE,

			created DATETIME NOT NULL DEFAULT CURRENT_TIMESTAMP,

			PRIMARY KEY (watchlist_id, asset_id)
		);
	"#,
];

/**
* Numbered migrations for the tables this service owns. Each runs once and is recorded in
* service_watchlist_schema_migration. Never edit one that has been deployed; add a new one instead.
*/
pub static MIGRATIONS: &[(&str, &[&str])] = &[
	("0001_watchlists", M0001_WATCHLISTS),
];
