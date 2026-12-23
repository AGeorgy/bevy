"""Contract checks for the three-path repetition screen."""
import unittest
from repeat_screen import crossover, covers_cycle, receipt


class RepetitionTests(unittest.TestCase):
    def test_partial_samples_do_not_cover_animated_zoom(self):
        self.assertTrue(covers_cycle([0.01, 0.3, 1.48, 2.5, 2.94]))
        self.assertFalse(covers_cycle([0.01, 1.5, 2.6]))
        self.assertFalse(covers_cycle([0.01, 1.0, 2.8, 2.97]))

    def test_crossovers_are_adjacent_and_noise_aware(self):
        self.assertEqual(crossover([10, 100, 1000], [1., -2., -3.], [0.1]*3), [(10,100)])
        self.assertIsNone(crossover([10,100,1000], [1.,None,-3.], [0.1]*3))
        self.assertIsNone(crossover([10,100], [0.05,-2.], [0.1]*2))
        self.assertEqual(crossover([10,100], [1.,2.], [0.1]*2), [])

    def test_compact_never_allocates_explicit_transforms(self):
        self.assertTrue(receipt("o13-compact",10000,[1,0,64,0],[0,1,0,0,0,0]))
        self.assertFalse(receipt("o13-compact",10000,[1,0,64,10000],[0,1,0,0,0,0]))
        self.assertFalse(receipt("o13-patterns",10,[0,0,0,10],[0]*6))
        self.assertFalse(receipt("o06-tiled",10,[0,0,0,9],[0]*6))
