"""Original buffer coordinates for the two saved Cove examples."""

import re


def original_range(text, start, end):
    r"""Map UTF-16 endpoints to raw UTF-8 bytes, retaining exact boundaries.

    >>> text = "\ufeff🐟e\u0301\r\n\t\r\n"
    >>> raw, positions, left, right = original_range(text, (0, 1), (1, 0))
    >>> (left, right) == (3, 12) and raw[left:right].decode() == "🐟e\u0301\r\n"
    True
    >>> positions
    {0: (0, 0), 3: (0, 1), 7: (0, 3), 8: (0, 4), 10: (0, 5), 12: (1, 0), 13: (1, 1), 15: (2, 0)}
    >>> original_range(text, (2, 0), (2, 0))[2:]
    (15, 15)
    >>> original_range(text, (0, 2), (1, 0))
    Traceback (most recent call last):
    ...
    KeyError: (0, 2)
    >>> original_range(text, (0, 0), (0, 1))
    Traceback (most recent call last):
    ...
    ValueError
    >>> original_range(text, (1, 0), (0, 5))
    Traceback (most recent call last):
    ...
    ValueError
    """
    raw = text.encode("utf-8")
    line = column = byte = 0
    positions = {0: (0, 0)}
    for token in re.findall(r"\r\n|[\s\S]", text):
        byte += len(token.encode("utf-8"))
        if token in ("\r", "\n", "\r\n"):
            line, column = line + 1, 0
        else:
            column += 2 if ord(token) > 0xFFFF else 1
        positions[byte] = (line, column)

    offsets = {pos: byte for byte, pos in positions.items()}
    left, right = offsets[start], offsets[end]
    # A position before the stripped BOM cannot round-trip through Session.
    if left > right or (left == 0 and text.startswith("\ufeff")):
        raise ValueError
    return raw, positions, left, right
