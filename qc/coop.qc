/*
Playing together. This file is Qooked's own. GPL-2.0-or-later.

A map has few places for a party, and whoever comes in where somebody stands telefrags him. LibreQuake's lq_e0m1, the first map of its first
episode, has a single place: there everybody died on arrival, and again when two came back in the same moment. So whoever finds his place
taken stands beside it, if there is room.
*/

// Would somebody who comes in at `where` telefrag a friend? (spawn_tdeath reaches a little further than a player.)
float(vector where) Coop_Taken =
{
	local entity friend;
	local vector way;

	friend = find (world, classname, "player");
	while (friend)
	{
		way = friend.origin - where;
		if (friend != self && friend.health > 0)
			if (fabs (way_x) < 36 && fabs (way_y) < 36 && fabs (way_z) < 60)
				return TRUE;
		friend = find (friend, classname, "player");
	}
	return FALSE;
};

// He is stuck in nothing here, and falls no deeper than from the place that the map gave him: there the floor is at `ground`. In lq_e0m1 it
// is 380 units below, so everybody falls into the map.
float(float ground) Coop_Fits =
{
	local float fits, below;

	// A step to nowhere tells whether he is stuck. The second flag is for a step without a floor.
	self.flags = self.flags | FL_ONGROUND | FL_PARTIALGROUND;
	fits = walkmove (0, 0);
	self.flags = self.flags - (self.flags & (FL_ONGROUND | FL_PARTIALGROUND));
	if (!fits || Coop_Taken (self.origin))
		return FALSE;

	traceline (self.origin, self.origin - '0 0 2048', TRUE, self);
	if (trace_endpos_z < ground - 64)
		return FALSE;
	below = pointcontents (trace_endpos + '0 0 1');
	return below != CONTENT_SLIME && below != CONTENT_LAVA;
};

// Looks for room around a place of the map: in the eight places beside it, from its left over its back, then 80 and 120 units away. After
// that once more a little higher, for stairs.
float(vector place) Coop_Beside =
{
	local vector way, up;
	local float n, far, ground;

	traceline (place, place - '0 0 2048', TRUE, self);
	ground = trace_endpos_z;
	way = '0 0 0';
	up = '0 0 0';
	while (up_z < 60)
	{
		n = 0;
		while (n < 24)
		{
			way_y = self.angles_y + 90 + n * 45;
			makevectors (way);
			far = 40 + 40 * floor (n * 0.125);
			if (n & 1)
				far = far * 1.42;
			traceline (place + up, place + up + v_forward * far, TRUE, self);
			if (trace_fraction == 1)
			{
				setorigin (self, place + up + v_forward * far);
				if (Coop_Fits (ground))
					return TRUE;
			}
			n = n + 1;
		}
		up_z = up_z + 30;
	}
	return FALSE;
};

entity() SelectSpawnPoint;

// Called by PutClientInServer when self has his size and stands in the place that the map gave him.
void() Coop_MakeRoom =
{
	local entity spot;
	local vector place, turned;
	local float n;

	if (!coop || !Coop_Taken (self.origin))
		return;

	place = self.origin;
	turned = self.angles;
	self.solid = SOLID_NOT;		// what he only tries touches no trigger
	n = 0;
	while (n < 8)
	{
		if (!Coop_Taken (self.origin))
			n = 8;
		else if (Coop_Beside (self.origin))
			n = 8;
		else if (n == 7)
		{
			// No room at all: as it always was.
			setorigin (self, place);
			self.angles = turned;
			n = 8;
		}
		else
		{
			// The next place of the map.
			spot = SelectSpawnPoint ();
			setorigin (self, spot.origin + '0 0 1');
			self.angles = spot.angles;
			n = n + 1;
		}
	}
	self.solid = SOLID_SLIDEBOX;
	setorigin (self, self.origin);
};
