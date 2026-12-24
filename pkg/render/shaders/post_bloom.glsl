// The part of a colour that spreads in the lens: next to nothing of what is dark, most of what is brighter than paper.
vec3 glare(vec3 c) { float l = max3(c); return c * (l / (l + 0.8)); }
