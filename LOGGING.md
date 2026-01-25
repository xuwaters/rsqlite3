# Logging System

This application now includes a file-based logging system for debugging.

## Log File Location

Logs are written to `sqlitui.log` in the current working directory.

## Log Levels

The logging system uses the following levels:
- **DEBUG**: Detailed diagnostic information (key presses, state changes)
- **INFO**: General informational messages (query execution, app startup/shutdown)
- **WARN**: Warning messages
- **ERROR**: Error messages

## What's Logged

### Ctrl+Enter Issue Debugging

The following events are logged to help debug the Ctrl+Enter behavior:

1. **All Enter key presses in the Editor**:
   - Key modifiers (CTRL, SUPER, etc.)
   - Whether modifiers are empty
   - Which code path was taken

2. **Query Execution**:
   - When `execute_custom_query()` is called
   - Query content and length
   - Whether the query was empty

3. **Application Lifecycle**:
   - Application startup
   - Application shutdown

## Viewing Logs

### Tail the log file in real-time:
```bash
tail -f sqlitui.log
```

### View the entire log:
```bash
cat sqlitui.log
```

### Clear the log:
```bash
rm sqlitui.log
```

## Example Log Output

```
2026-01-24 12:34:56 [INFO] Starting sqlitui
2026-01-24 12:35:10 [DEBUG] Enter key pressed in Editor - modifiers: CONTROL, CTRL: true, SUPER: false, is_empty: false
2026-01-24 12:35:10 [INFO] Executing query via Ctrl+Enter
2026-01-24 12:35:10 [DEBUG] execute_custom_query called - query length: 23 chars, trimmed empty: false
2026-01-24 12:35:10 [INFO] Executing query: SELECT * FROM users
```

## Troubleshooting

If the Ctrl+Enter is not working as expected:

1. Check the log file for Enter key presses
2. Verify the modifiers are being detected correctly
3. Confirm that `execute_custom_query()` is being called
4. Check if the query is empty

The logs will show exactly which code path is being taken when you press Ctrl+Enter.
