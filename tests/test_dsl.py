"""Comprehensive test suite for planfile-dsl."""

from planfile_dsl import parse_dsl, evaluate_filter, DSLParser, HAS_RUST_DSL


def test_parse_english_create():
    cmd = parse_dsl("create ticket 'Fix auth token bug' priority=critical labels=auth,security")
    assert cmd.verb == "create"
    assert cmd.object_type == "ticket"
    assert cmd.target == "Fix auth token bug"
    assert cmd.params["priority"] == "critical"
    assert cmd.params["labels"] == ["auth", "security"]
    assert cmd.params["title"] == "Fix auth token bug"
    assert cmd.is_valid is True


def test_parse_polish_create():
    cmd = parse_dsl("dodaj zadanie 'Napraw logowanie' priority=high tagi=auth,bug")
    assert cmd.verb == "create"
    assert cmd.object_type == "ticket"
    assert cmd.target == "Napraw logowanie"
    assert cmd.params["priority"] == "high"
    assert cmd.params["tagi"] == ["auth", "bug"]
    assert cmd.is_valid is True


def test_parse_status_adjectives():
    # 'pokaż otwarte zadania' -> verb=list, object=ticket, status=todo
    cmd = parse_dsl("pokaż otwarte zadania")
    assert cmd.verb == "list"
    assert cmd.object_type == "ticket"
    assert cmd.params.get("status") == "todo"

    # 'list open tickets'
    cmd2 = parse_dsl("list open tickets")
    assert cmd2.verb == "list"
    assert cmd2.object_type == "ticket"
    assert cmd2.params.get("status") == "todo"


def test_parse_done_and_delete():
    cmd = parse_dsl("done ticket PLF-001")
    assert cmd.verb == "done"
    assert cmd.object_type == "ticket"
    assert cmd.target == "PLF-001"

    cmd2 = parse_dsl("zamknij PLF-002")
    assert cmd2.verb == "done"
    assert cmd2.target == "PLF-002"

    cmd3 = parse_dsl("usuń zadanie PLF-003")
    assert cmd3.verb == "delete"
    assert cmd3.target == "PLF-003"


def test_parse_entity_operation():
    cmd = parse_dsl("ticket.create 'Refactor caching' priority=normal")
    assert cmd.verb == "create"
    assert cmd.object_type == "ticket"
    assert cmd.target == "Refactor caching"
    assert cmd.params["priority"] == "normal"


def test_parse_modifiers_where_and_to():
    cmd = parse_dsl("pokaż zadania where sprint=current priority=high")
    assert cmd.verb == "list"
    assert cmd.object_type == "ticket"
    assert cmd.params.get("sprint") == "current"
    assert cmd.params.get("priority") == "high"

    cmd2 = parse_dsl("move ticket PLF-042 to sprint-3")
    assert cmd2.verb == "move"
    assert cmd2.object_type == "ticket"
    assert cmd2.target == "PLF-042"
    assert cmd2.params.get("to") == "sprint-3"


def test_parse_type_coercion():
    cmd = parse_dsl("update ticket PLF-100 active=true count=42 ratio=3.14")
    assert cmd.params["active"] is True
    assert cmd.params["count"] == 42
    assert abs(cmd.params["ratio"] - 3.14) < 1e-5


def test_evaluate_filter():
    tickets = [
        {"id": "T1", "status": "open", "priority": "high", "labels": ["auth", "bug"]},
        {"id": "T2", "status": "open", "priority": "low", "labels": ["docs"]},
        {"id": "T3", "status": "done", "priority": "high", "labels": ["auth"]},
    ]

    res = evaluate_filter(tickets, {"status": "open", "priority": "high"})
    assert len(res) == 1
    assert res[0]["id"] == "T1"

    res_label = evaluate_filter(tickets, {"labels": "auth"})
    assert len(res_label) == 2
    assert {t["id"] for t in res_label} == {"T1", "T3"}


def test_dsl_parser_class():
    parser = DSLParser()
    cmd = parser.parse("list tickets")
    assert cmd.verb == "list"
    assert cmd.object_type == "ticket"
