"""Exercise the plugin's exact read-only query against a synthetic Phoenix cache."""
import json
import sqlite3
import unittest
from pathlib import Path

SQL = (Path(__file__).resolve().parents[1] /
       "plugins/force-owner-crown/src/owner.sql").read_text(encoding="utf-8")


class OwnerTests(unittest.TestCase):
    def setUp(self):
        self.db = sqlite3.connect(":memory:")
        self.addCleanup(self.db.close)
        for table in ("channels", "guilds"):
            self.db.execute(f"CREATE TABLE {table} (k TEXT PRIMARY KEY, v BLOB)")
        for guild, channel in [(123, 11), (123, 12), (456, 21), (0, 31)]:
            self.db.execute("INSERT INTO channels VALUES (?, ?)",
                            (f"{guild:020}:{channel:020}", b"{}"))
        self.guild(123, {"properties": {"owner_id": "1220000000000000031"}})
        self.guild(456, {"owner_id": 1320000000000000063})

    def guild(self, guild, data):
        self.db.execute("INSERT OR REPLACE INTO guilds VALUES (?, ?)",
                        (f"{guild:020}", json.dumps(data).encode()))

    def lookup(self, channel):
        row = self.db.execute(SQL, (f"{channel:020}",)).fetchone()
        return row[0] if row else None

    def test_switch_servers(self):
        self.assertEqual(self.lookup(11), "1220000000000000031")
        self.assertEqual(self.lookup(21), 1320000000000000063)
        self.assertEqual(self.lookup(12), "1220000000000000031")

    def test_dm_and_unknown_channel(self):
        self.guild(0, {"owner_id": "123"})
        self.assertIsNone(self.lookup(31))
        self.assertIsNone(self.lookup(99))

    def test_transfer_and_missing_owner(self):
        self.guild(456, {"owner_id": "222"})
        self.assertEqual(self.lookup(21), "222")
        self.guild(456, {})
        self.assertIsNone(self.lookup(21))

    def test_invalid_cache(self):
        self.db.execute("UPDATE guilds SET v = ?", (b"invalid",))
        self.assertIsNone(self.lookup(11))

    def test_read_only(self):
        self.db.execute("PRAGMA query_only = ON")
        self.assertEqual(self.lookup(21), 1320000000000000063)


if __name__ == "__main__":
    unittest.main()
