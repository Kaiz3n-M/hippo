import unittest

from stencil.cutlist import cut_list, format_cut_list, sheets_needed
from stencil.job import Job, Piece


class CutListTest(unittest.TestCase):
    def test_row_keeps_size_of_sawn_piece(self):
        job = Job("x", [Piece("door", "foamex", 5, 600, 300)])
        row = cut_list(job)[0]
        self.assertEqual((row["width"], row["height"]), (600, 300))

    def test_too_large_piece_is_refused(self):
        job = Job("x", [Piece("wall", "acrylic", 3, 2500, 1600)])
        with self.assertRaises(ValueError):
            cut_list(job)

    def test_sheets_are_rounded_up(self):
        job = Job("x", [Piece("panel", "composite", 3, 1500, 1000, qty=4)])
        self.assertEqual(sheets_needed(job), {("composite", 3): 2})

    def test_printed_form_names_the_piece(self):
        job = Job("x", [Piece("door", "foamex", 5, 600, 300)])
        self.assertIn("door", format_cut_list(cut_list(job)))


if __name__ == "__main__":
    unittest.main()
