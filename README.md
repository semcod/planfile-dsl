# planfile-dsl

Ultra-fast bilingual (English/Polish) natural language DSL command parser and filter evaluator with Rust acceleration for `planfile`.

## Features
- **Bilingual Command Lexer & Parser**: Parses natural language commands in English and Polish (with/without Polish diacritics).
- **Fast Entity.Operation Support**: Recognizes `ticket.create`, `ticket.list`, `sprint.show`.
- **Quote-aware Tokenizer**: Handles single quotes, double quotes, and unquoted strings seamlessly.
- **Key-Value & Filter Extraction**: Parses `key=value`, `to <target>`, `where <key>=<val> and ...`.
- **Type Coercion**: Automatically coerces booleans (`true/false`, `tak/nie`), integers, floats, and comma-separated lists (`labels=a,b,c`).
- **High-Throughput Filter Evaluator**: Evaluates query criteria against collections of tickets in microseconds.

## Installation
```bash
pip install planfile-dsl
```

## Usage
```python
from planfile_dsl import parse_dsl

cmd = parse_dsl("dodaj zadanie 'Fix login bug' priority=high labels=auth,bug")
print(cmd.verb)        # 'create'
print(cmd.object_type) # 'ticket'
print(cmd.target)      # 'Fix login bug'
print(cmd.params)      # {'priority': 'high', 'labels': ['auth', 'bug'], 'title': 'Fix login bug'}
```
