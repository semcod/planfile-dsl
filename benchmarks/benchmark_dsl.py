"""Benchmark comparing planfile-dsl against pure Python DSLParser."""

import time
from planfile_dsl import parse_dsl, evaluate_filter, HAS_RUST_DSL
from planfile.dsl.parser import DSLParser as PyDSLParser


COMMANDS = [
    "create ticket 'Implement payment gateway' priority=critical labels=billing,stripe",
    "dodaj zadanie 'Napraw błąd walidacji' priority=high tagi=auth,security",
    "pokaż otwarte zadania where sprint=sprint-12 priority=high",
    "done ticket PLF-042",
    "zamknij PLF-099",
    "move ticket PLF-101 to sprint-14",
    "ticket.create 'Refactor SQLite indexes' priority=normal",
    "usuń zadanie PLF-200",
    "list tickets sprint=current status=open",
    "update ticket PLF-001 active=true count=50",
]


def generate_synthetic_tickets(count: int = 5000):
    tickets = []
    priorities = ["low", "normal", "high", "critical"]  # len 4
    statuses = ["open", "in_progress", "done"]            # len 3
    sprints = ["sprint-1", "sprint-2", "sprint-3", "sprint-4", "current"]  # len 5
    all_labels = [["backend"], ["frontend"], ["auth", "bug"], ["docs"], ["security", "auth"]]

    for i in range(count):
        tickets.append({
            "id": f"PLF-{i:04d}",
            "title": f"Task number {i}",
            "priority": priorities[i % len(priorities)],
            "status": statuses[i % len(statuses)],
            "sprint": sprints[i % len(sprints)],
            "labels": all_labels[i % len(all_labels)],
        })
    return tickets


def main():
    print(f"=== Planfile DSL Benchmark (HAS_RUST_DSL={HAS_RUST_DSL}) ===")

    py_parser = PyDSLParser()

    # 1. Parsing Benchmark (10,000 command parses)
    iterations = 1000
    total_commands = iterations * len(COMMANDS)
    print(f"\n[Test 1] Parsing {total_commands} commands:")

    # Pure Python
    t0 = time.perf_counter()
    for _ in range(iterations):
        for cmd_str in COMMANDS:
            py_parser.parse(cmd_str)
    py_parse_time = (time.perf_counter() - t0) * 1000

    # Rust
    t0 = time.perf_counter()
    for _ in range(iterations):
        for cmd_str in COMMANDS:
            parse_dsl(cmd_str)
    rs_parse_time = (time.perf_counter() - t0) * 1000

    parse_speedup = py_parse_time / rs_parse_time if rs_parse_time > 0 else float("inf")
    print(f"  Pure Python parse time: {py_parse_time:.2f} ms ({total_commands / (py_parse_time / 1000):.0f} cmd/s)")
    print(f"  Rust parse time:        {rs_parse_time:.2f} ms ({total_commands / (rs_parse_time / 1000):.0f} cmd/s)")
    print(f"  Speedup:                {parse_speedup:.1f}x")

    # 2. Filter Evaluation Benchmark
    ticket_count = 5000
    print(f"\n[Test 2] Filter Evaluation on {ticket_count} tickets:")
    tickets = generate_synthetic_tickets(ticket_count)
    criteria = {"status": "open", "priority": "high", "sprint": "current"}

    # Pure Python filter
    t0 = time.perf_counter()
    for _ in range(50):
        res_py = [
            t for t in tickets
            if t["status"] == "open" and t["priority"] == "high" and t["sprint"] == "current"
        ]
    py_filter_time = (time.perf_counter() - t0) / 50 * 1000

    # Rust evaluate_filter
    t0 = time.perf_counter()
    for _ in range(50):
        res_rs = evaluate_filter(tickets, criteria)
    rs_filter_time = (time.perf_counter() - t0) / 50 * 1000

    filter_speedup = py_filter_time / rs_filter_time if rs_filter_time > 0 else float("inf")
    print(f"  Pure Python filter: {py_filter_time:.3f} ms")
    print(f"  Rust evaluate_filter: {rs_filter_time:.3f} ms")
    print(f"  Speedup:             {filter_speedup:.1f}x")
    print(f"  Matching tickets:    {len(res_rs)}")


if __name__ == "__main__":
    main()
