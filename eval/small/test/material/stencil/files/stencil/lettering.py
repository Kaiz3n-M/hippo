"""Prices for cut vinyl lettering."""

from .materials import FILM_RATES


def count_letters(text):
    return sum(1 for char in text if not char.isspace())


def price_lettering(text, height_mm, film="cast"):
    """Price in pounds of one line of lettering."""
    if film not in FILM_RATES:
        raise KeyError(f"unknown film: {film}")
    if height_mm <= 0:
        raise ValueError("letter height must be positive")
    return round(count_letters(text) * FILM_RATES[film] * height_mm / 100, 2)


def lettering_line(item):
    """A described and priced line for a quote."""
    return {
        "description": f'"{item.text}" {item.height_mm} mm {item.film}',
        "letters": count_letters(item.text),
        "amount": price_lettering(item.text, item.height_mm, item.film),
    }
