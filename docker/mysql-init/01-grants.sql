-- Runs once, when the MySQL data directory is created: each test run works
-- in a database of its own (`runique_test_<id>`), which the account creates.
GRANT ALL PRIVILEGES ON *.* TO 'runique'@'%' WITH GRANT OPTION;
