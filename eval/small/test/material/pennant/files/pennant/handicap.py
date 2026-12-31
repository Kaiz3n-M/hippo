"""Clock times and yardstick correction."""


def parse_clock(text):
    """Turn 'h:mm:ss' or 'mm:ss' into seconds."""
    parts = text.strip().split(":")
    if len(parts) not in (2, 3) or not all(p.isdigit() for p in parts):
        raise ValueError(f"bad time: {text!r}")
    seconds = 0
    for part in parts:
        seconds = seconds * 60 + int(part)
    return seconds


def elapsed(start, finish):
    """Seconds between the gun and a boat crossing the line."""
    span = parse_clock(finish) - parse_clock(start)
    if span <= 0:
        raise ValueError("finish is not after the start")
    return span


def corrected_time(elapsed_seconds, yardstick):
    """Portsmouth style correction: elapsed * 1000 / yardstick."""
    if yardstick <= 0:
        raise ValueError("yardstick must be positive")
    return elapsed_seconds * 1000 / yardstick


def format_duration(seconds):
    """Show a number of seconds as m:ss or h:mm:ss."""
    total = int(round(seconds))
    hours, rest = divmod(total, 3600)
    minutes, secs = divmod(rest, 60)
    if hours:
        return f"{hours}:{minutes:02d}:{secs:02d}"
    return f"{minutes}:{secs:02d}"
