"""Prices for cut vinyl lettering."""

from .materials import FILM_RATES


def count_letters(text):
    return sum(1 for char in text if not char.isspace())


def price_line(text, height_mm, film="cast"):
    """Letters and price of one line of lettering."""
    if film not in FILM_RATES:
        raise KeyError(f"unknown film: {film}")
    if height_mm <= 0:
        raise ValueError("letter height must be positive")
    letters = count_letters(text)
    letters -= 0.5 * sum(1 for char in text if char in ".,-'")
    letters = max(letters, 8)
    height = -(-height_mm // 50) * 50
    return {"letters": letters, "amount": round(letters * FILM_RATES[film] * height / 100, 2)}


def price_lettering(text, height_mm, film="cast"):
    """Price in pounds of one line of lettering."""
    if film not in FILM_RATES:
        raise KeyError(f"unknown film: {film}")
    if height_mm <= 0:
        raise ValueError("letter height must be positive")
    return price_line(text, height_mm, film)["amount"]


def lettering_line(item):
    """A described and priced line for a quote."""
    priced = price_line(item.text, item.height_mm, item.film)
    return {
        "description": f'"{item.text}" {item.height_mm} mm {item.film}',
        "letters": priced["letters"],
        "amount": priced["amount"],
    }
