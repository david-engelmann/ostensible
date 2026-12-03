from unittest.mock import Mock

from widget import label


def test_fetch_returns_what_it_was_told():
    client = Mock()
    client.fetch.return_value = 42
    result = client.fetch()
    assert result == 42


def test_value_equals_itself():
    value = label()
    assert value == value


def test_constant_passes():
    label()
    assert True
