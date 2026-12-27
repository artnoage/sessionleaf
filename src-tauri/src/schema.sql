PRAGMA user_version=1;
CREATE TABLE settings(id INTEGER PRIMARY KEY CHECK(id=1), body TEXT NOT NULL, drafts TEXT NOT NULL);
CREATE TABLE clients(id TEXT PRIMARY KEY, body TEXT NOT NULL);
CREATE TABLE visits(id TEXT PRIMARY KEY, client TEXT NOT NULL REFERENCES clients, body TEXT NOT NULL);
CREATE TABLE payments(id TEXT PRIMARY KEY, client TEXT NOT NULL REFERENCES clients, body TEXT NOT NULL);
CREATE TABLE allocations(payment TEXT NOT NULL REFERENCES payments, visit TEXT NOT NULL REFERENCES visits, body TEXT NOT NULL);
CREATE TABLE invoices(id TEXT PRIMARY KEY, number TEXT UNIQUE NOT NULL, body TEXT NOT NULL, pdf BLOB NOT NULL, cancellation BLOB);
CREATE TABLE billed(visit TEXT PRIMARY KEY REFERENCES visits, invoice TEXT NOT NULL REFERENCES invoices);
CREATE TABLE expenses(id TEXT PRIMARY KEY, body TEXT NOT NULL, receipt BLOB, extension TEXT);
CREATE TABLE operations(rev INTEGER PRIMARY KEY, token TEXT UNIQUE NOT NULL, action TEXT NOT NULL, at TEXT DEFAULT CURRENT_TIMESTAMP, result TEXT NOT NULL);
CREATE TABLE history(entity TEXT NOT NULL, previous TEXT NOT NULL, at TEXT DEFAULT CURRENT_TIMESTAMP);
CREATE TRIGGER keep_client BEFORE UPDATE ON clients BEGIN
  INSERT INTO history(entity,previous) VALUES(old.id,old.body);
END;
CREATE TRIGGER keep_rate BEFORE UPDATE OF body ON settings WHEN old.body!=new.body BEGIN
  INSERT INTO history(entity,previous) VALUES('practice',old.body);
END;
CREATE TRIGGER keep_session BEFORE UPDATE ON visits BEGIN
  INSERT INTO history(entity,previous) VALUES(old.id,old.body);
END;
CREATE TRIGGER keep_expense BEFORE UPDATE ON expenses BEGIN
  INSERT INTO history(entity,previous) VALUES(old.id,old.body);
END;
CREATE TRIGGER keep_invoice BEFORE UPDATE OF number,pdf ON invoices BEGIN
  SELECT RAISE(ABORT,'Issued documents are immutable');
END;
