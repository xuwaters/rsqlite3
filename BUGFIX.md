# Bug Fix: Table Column Alignment with Colors

## Issue
When colors were enabled in table mode (`--mode table --header --color`), the column separators did not align properly between rows. Colored rows appeared misaligned compared to non-colored rows.

## Root Cause
The issue was caused by ANSI escape codes being counted in the string width calculation. When formatting colored text like this:

```rust
// WRONG - ANSI codes affect width calculation
format!("{:<width$}", Color::Cyan.bold().paint(text), width = width)
```

The ANSI escape codes (e.g., `\x1b[1;36m` for cyan bold, `\x1b[0m` for reset) were being included in the padding calculation, causing the visual output to be shorter than expected.

### Example Problem
```
┌────┬───────┐
│ id │ name  │  <- Header with color codes
├────┼───────┤
│ 1  │ Alice │  <- Normal row (correct width)
│ [2;37m2 [0m │ [2;37mBob[0m │  <- Colored row (appears misaligned)
```

The ANSI codes take up bytes in the string but are invisible when rendered, so the padding calculation was off.

## Solution
Changed the colorization functions to **pad first, then apply color**:

```rust
// CORRECT - Pad first, then colorize
fn colorize_header(text: &str, width: usize) -> String {
    let padded = format!("{:<width$}", text, width = width);
    Color::Cyan.bold().paint(padded).to_string()
}
```

This ensures:
1. Text is padded to the correct visual width
2. ANSI codes are added after padding, not affecting the width calculation
3. All rows align perfectly regardless of color

## Files Changed
- **src/output.rs**
  - Modified `colorize_header()` function
  - Modified `colorize_null()` function
  - Modified `colorize_alt_row()` function
  - Updated table formatting code to use truncated text before colorizing

## Testing
Tested with:
- ✅ Tables with mixed colored and non-colored rows
- ✅ NULL values (colored differently)
- ✅ Alternating row colors
- ✅ Various column widths
- ✅ Both `--color` and `--no-color` modes

## Visual Comparison

### After Fix (Correct)
```
┌────┬────────────┬─────────────┬─────────┐
│ id │ name       │ category    │ price   │
├────┼────────────┼─────────────┼─────────┤
│ 1  │ Laptop     │ Electronics │ 1299.99 │
│ 2  │ Mouse      │ Electronics │ 29.99   │  <- Properly aligned
│ 3  │ Desk Chair │             │ 249.5   │  <- NULL values aligned
└────┴────────────┴─────────────┴─────────┘
```

All column separators (`│`) are perfectly vertical, regardless of whether the row has colors or NULL values.

## Technical Details

### ANSI Escape Code Examples
- Bold Cyan: `\x1b[1;36m` (7 bytes, 0 visual width)
- Reset: `\x1b[0m` (4 bytes, 0 visual width)
- Dimmed: `\x1b[2;37m` (7 bytes, 0 visual width)

A colored string like "Bob" with dimmed color:
- Raw bytes: `\x1b[2;37mBob\x1b[0m` (14 bytes total)
- Visual width: 3 characters

If we pad after colorizing, the padding calculation sees 14 bytes and thinks it needs less padding, resulting in misalignment.

### The Fix in Action

**Before (wrong):**
```rust
// String is "Bob" (3 chars) + ANSI codes (11 chars) = 14 chars total
// Format tries to pad to 10 chars, but it's already "14", so no padding
format!("{:<10}", Color::Dimmed.paint("Bob"))
// Result: "\x1b[2;37mBob\x1b[0m" (visually 3 chars, not 10)
```

**After (correct):**
```rust
// First pad "Bob" to 10 chars: "Bob       " (10 chars)
let padded = format!("{:<10}", "Bob");
// Then colorize: "\x1b[2;37mBob       \x1b[0m"
Color::Dimmed.paint(padded)
// Result: visually 10 chars as expected
```

## Impact
- ✅ Fixes all table alignment issues with colors
- ✅ No performance impact
- ✅ No changes to API or behavior (except fixing the bug)
- ✅ Works with all color modes and combinations

## Verification
Run these commands to verify the fix:

```bash
# Create test data
rsqlite3 test.db "CREATE TABLE t(a TEXT, b TEXT, c INT);"
rsqlite3 test.db "INSERT INTO t VALUES ('Short', 'Medium text', 1);"
rsqlite3 test.db "INSERT INTO t VALUES ('Long text here', NULL, 2);"

# Test with colors - should align perfectly
rsqlite3 test.db "SELECT * FROM t" --mode table --header --color

# Test without colors - should also align perfectly
rsqlite3 test.db "SELECT * FROM t" --mode table --header
```

Both outputs should have perfectly aligned columns.
