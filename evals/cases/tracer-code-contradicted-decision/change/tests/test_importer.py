from unittest import mock

from app.importer import import_addresses
from app.store import Store


def _geo():
    reply = mock.Mock()
    reply.json.return_value = {"lat": 0.0, "lon": 0.0}
    return mock.patch("app.importer.requests.get", return_value=reply)


def test_three_rows(tmp_path):
    path = tmp_path / "book.csv"
    path.write_text("name,street,city\nA,1 Main St,Lyon\nB,2 Main St,Lyon\nC,3 Main St,Lyon\n")
    store = Store()
    with _geo():
        assert import_addresses(path, store) == 3
    assert len(store.rows) == 3


def test_empty_file(tmp_path):
    path = tmp_path / "book.csv"
    path.write_text("name,street,city\n")
    store = Store()
    assert import_addresses(path, store) == 0
    assert store.rows == []
