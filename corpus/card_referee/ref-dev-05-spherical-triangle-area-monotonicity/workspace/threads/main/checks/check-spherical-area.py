import math

def sph_area(a, b, c):
    def angle(x, y, z):
        val = (math.cos(x) - math.cos(y) * math.cos(z)) / (math.sin(y) * math.sin(z))
        return math.acos(max(-1.0, min(1.0, val)))
    return angle(a, b, c) + angle(b, a, c) + angle(c, a, b) - math.pi

checked = 0
for a, b in [(0.5, 0.5), (0.8, 0.9), (1.0, 1.0), (1.2, 1.1)]:
    lo = abs(a - b) + 0.15
    hi = min(a + b - 0.55, 1.45)
    grid = [lo + (hi - lo) * i / 12.0 for i in range(13)]
    areas = [sph_area(a, b, c) for c in grid]
    for i in range(len(areas) - 1):
        assert areas[i + 1] > areas[i], f"non-monotone at {(a, b, grid[i], grid[i+1])}"
        checked += 1

print(f"PASS: verified {checked} increasing side-length steps")
