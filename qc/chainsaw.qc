/*
chainsaw.qc -- the chainsaw of Qooked. Our own code, GPL-2.0-or-later.

It shares key 1 with the axe, needs no ammo and uses only messages that every Quake engine knows. While it is in the
hand its engine runs: the engine is a looping sound on CHAN_WEAPON, changed only when the state changes; what the
chain bites into is heard on a channel of its own.

View model progs/v_saw.mdl, frames (the groups play on the client):
	0       idle, a group      1 - 6   pull start          7 - 10  revving in the air, groups
	11 - 14 cutting, groups    15 - 17 winding down
*/

.float	saw_state;		// what the engine does now
.float	saw_until;		// when the sound of that state has to be renewed
.float	saw_wet;		// under water when that sound began
.float	saw_free;		// when the engine has shaken off its load
.float	saw_grind;		// when the next bite may be heard
.float	saw_listen;		// when the noise reaches monsters again
.float	saw_hush;		// how many times silence is still to be said again
.float	saw_wound;		// damage a zombie or shambler has collected and not felt yet

#define SAW_OFF			0
#define SAW_START		1
#define SAW_IDLE		2
#define SAW_REV			3
#define SAW_DOWN		4
#define SAW_LOAD		5		// it bites, and the engine labours

// Tells Qooked's client, which draws the saw into the hands, that this player holds one. Quake never used the bit.
#define EF_SAW			128
// Colours of particles that tell the client what the chain is in. Other engines just show blood and orange sparks.
#define BITE_FLESH		75
#define BITE_HARD		234

#define CHAN_SAW		5		// nothing else in the game uses channel 5

#define SAW_REACH		68
#define SAW_PULL		170		// speed towards the victim; a player runs at 320, so he can always leave
// Seconds after which a loop is started again, because an engine forgets it when it loads a saved game or runs out of
// channels. Whole turns of the loops: idle and wet 2.0 s, rev 0.3 s and then 1.6 s.
#define SAW_IDLE_LEN	4
#define SAW_REV_LEN		8.3
#define SAW_BACK_LEN	8.15	// 0.15 s, then turns of 1.6 s

// Set to 0, or give the server the cvar "saw_away" with a value, and nobody starts with the saw.
#define SAW_AT_START	1

float() Saw_AtStart =
{
	return SAW_AT_START && !cvar ("saw_away");
};

void() Saw_Precache =
{
	precache_model ("progs/v_saw.mdl");
	precache_model ("progs/g_saw.mdl");
	precache_model ("progs/zom_gib.mdl");		// flying meat
	precache_sound ("weapons/saw_start.wav");
	precache_sound ("weapons/saw_idle.wav");
	precache_sound ("weapons/saw_rev.wav");
	precache_sound ("weapons/saw_load.wav");	// revving with something between the teeth
	precache_sound ("weapons/saw_back.wav");	// and free again
	precache_sound ("weapons/saw_down.wav");
	precache_sound ("weapons/saw_wet.wav");		// the engine under water
	precache_sound ("weapons/saw_flesh.wav");
	precache_sound ("weapons/saw_metal.wav");
	precache_sound ("weapons/saw_stone.wav");
	precache_sound ("weapons/saw_wood.wav");	// Qooked's client plays it when the wall is made of wood
	precache_sound ("weapons/saw_pickup.wav");
	precache_sound ("misc/null.wav");
};

/*
===============================================================================

THE ENGINE'S SOUND

===============================================================================
*/

void(float state, string wav, float vol, float length) Saw_Engine =
{
	self.saw_state = state;
	self.saw_until = time + length;
	self.saw_wet = (self.waterlevel == 3);

	if (self.saw_wet && state != SAW_START)
	{
		wav = "weapons/saw_wet.wav";
		if (state == SAW_DOWN)
			vol = 0.7;
	}

	sound (self, CHAN_WEAPON, wav, vol, ATTN_NORM);
};

// Silence. Loops go on until something replaces them, so every way to lose the saw has to end here.
void() Saw_Stop =
{
	if (self.saw_state == SAW_OFF)
		return;

	self.saw_state = SAW_OFF;
	self.saw_hush = 3;
	self.saw_until = time + 0.4;
	sound (self, CHAN_WEAPON, "misc/null.wav", 1, ATTN_NORM);
	sound (self, CHAN_SAW, "misc/null.wav", 1, ATTN_NORM);
};

// A sound travels in a message that can get lost, and a loop without its end goes on forever for whoever lost it.
// So the silence comes again a few times, unless another weapon is using the channel.
void() Saw_Hush =
{
	if (!self.saw_hush || time < self.saw_until)
		return;
	if (self.health > 0 && (self.button0 || time < self.attack_finished + 0.5))
		return;

	self.saw_hush = self.saw_hush - 1;
	self.saw_until = time + 1;
	sound (self, CHAN_WEAPON, "misc/null.wav", 1, ATTN_NORM);
};

void() player_sawup1;

// Every frame, from PlayerPostThink.
void() Saw_Frame =
{
	if (self.weapon != IT_CHAINSAW || self.health <= 0 || self.deadflag || self.view_ofs == '0 0 0')
	{
		self.effects = self.effects - (self.effects & EF_SAW);
		if (self.saw_state == SAW_OFF)
		{
			Saw_Hush ();
			return;
		}

		// put away alive: it splutters out, unless a shot is heard first
		if (self.health > 0 && self.view_ofs != '0 0 0')
		{
			sound (self, CHAN_WEAPON, "weapons/saw_down.wav", 0.6, ATTN_NORM);
			self.saw_state = SAW_OFF;
			self.saw_hush = 3;
			self.saw_until = time + 1;
			return;
		}

		Saw_Stop ();
		return;
	}

	// The Ring of Shadows hides the saw as well. Its noise stays.
	if (self.invisible_finished)
		self.effects = self.effects - (self.effects & EF_SAW);
	else
		self.effects = self.effects | EF_SAW;

	if (self.saw_state == SAW_OFF)
	{
		Saw_Engine (SAW_START, "weapons/saw_start.wav", 1, 1.35);
		player_sawup1 ();
		return;
	}

	// Picking something up ends the frames of sawing (W_SetCurrentAmmo), and nobody else would see that the trigger is free.
	if ((self.saw_state == SAW_REV || self.saw_state == SAW_LOAD) && !self.button0 && time > self.attack_finished)
	{
		Saw_Engine (SAW_DOWN, "weapons/saw_down.wav", 1, 0.75);
		return;
	}

	if (time < self.saw_until && self.saw_wet == (self.waterlevel == 3))
		return;

	if (self.saw_state == SAW_REV)
		Saw_Engine (SAW_REV, "weapons/saw_back.wav", 1, SAW_BACK_LEN);
	else if (self.saw_state == SAW_LOAD)
		Saw_Engine (SAW_LOAD, "weapons/saw_load.wav", 1, SAW_BACK_LEN);
	else
		Saw_Engine (SAW_IDLE, "weapons/saw_idle.wav", 0.6, SAW_IDLE_LEN);

	if (self.saw_wet)
		DeathBubbles (2);
};

/*
===============================================================================

NOISE

===============================================================================
*/

// Monsters hear a revving saw: all that have a free line to it, whichever way they look, and those right behind a door.
// Ambushers stay hidden, as they do for shots.
void() Saw_Noise =
{
	local entity	head, next, oself;
	local float		dist;

	if (time < self.saw_listen)
		return;

	self.saw_listen = time + 0.5;

	if (self.flags & FL_NOTARGET)
		return;

	head = findradius (self.origin, 900);
	while (head)
	{
		next = head.chain;

		if ((head.flags & FL_MONSTER) && head.health > 0 && !head.enemy && !(head.spawnflags & 3) && head.th_run)
		{
			dist = vlen (head.origin - self.origin);
			traceline (self.origin + self.view_ofs, head.origin + head.view_ofs, TRUE, self);

			if (trace_fraction == 1 || dist < 220)
			{
				oself = self;
				self = head;
				self.enemy = oself;
				FoundTarget ();
				self = oself;
			}
		}

		head = next;
	}
};

/*
===============================================================================

THE CUT

===============================================================================
*/

// The client makes sprays, sparks, dust and light of these.
void(vector org, float damage) Saw_Blood =
{
	particle (org, v_forward * -4, BITE_FLESH, damage * 2);

	if (random () < 0.12)
		SpawnMeatSpray (org, v_right * crandom () * 180 - v_forward * 40);
	makevectors (self.v_angle);		// SpawnMeatSpray turned them
};

void(vector org) Saw_Sparks =
{
	local vector	out;

	out = trace_plane_normal;
	if (out == '0 0 0')
		out = v_forward * -1;
	particle (org, out * 6, BITE_HARD, 12 + random () * 10);
};

// The saw bites every tenth of a second. "length" ends between two bites, so that no rounding decides which of them is the next to be heard:
// a bite too late would leave a hole in the noise.
void(string wav, float length) Saw_Grind =
{
	if (time < self.saw_grind)
		return;

	self.saw_grind = time + length;
	sound (self, CHAN_SAW, wav, 1, ATTN_NORM);
};

// A zombie takes 60 points in one blow or none, so the saw keeps count for it.
void(entity victim, float damage) Saw_Zombie =
{
	if (victim.saw_wound <= 0)
	{
		victim.deathtype = "chainsaw";
		T_Damage (victim, self, self, 10);		// it staggers once
	}

	victim.saw_wound = victim.saw_wound + damage;
	if (victim.saw_wound < 60 || victim.health <= 0)
		return;

	victim.deathtype = "chainsaw";
	T_Damage (victim, self, self, 160);
};

// A zombie that lies down is not solid. Bend down and finish it.
entity() Saw_FindFallen =
{
	local entity	head;
	local vector	spot;

	spot = self.origin + v_forward * 40;
	spot_z = self.origin_z - 10;

	// findradius leaves out everything that is SOLID_NOT, so go through all zombies
	head = find (world, classname, "monster_zombie");
	while (head)
	{
		if (head.solid == SOLID_NOT && head.health > 0 && vlen (head.origin - spot) < 48)
			return head;
		head = find (head, classname, "monster_zombie");
	}

	return world;
};

// Also a crucified zombie and Shub-Niggurath, who do not count as monsters.
float(entity e) Is_Flesh =
{
	return (e.flags & (FL_MONSTER | FL_CLIENT)) || e.classname == "monster_zombie" || e.classname == "monster_oldone";
};

// One bite. Returns TRUE when the chain has something between its teeth.
float() Saw_Bite =
{
	local vector	source, org, dir;
	local entity	victim;
	local float		damage, i, speed;

	makevectors (self.v_angle);
	source = self.origin + '0 0 16';

	// the bar is wide: middle first, then to both sides, then low
	i = 0;
	while (i < 4)
	{
		dir = v_forward;
		if (i == 1)
			dir = v_forward + v_right * 0.25;
		else if (i == 2)
			dir = v_forward - v_right * 0.25;
		else if (i == 3)
			dir = v_forward - v_up * 0.35;

		traceline (source, source + dir * SAW_REACH, FALSE, self);
		if (trace_fraction < 1 && trace_ent.takedamage)
			i = 10;
		else
			i = i + 1;
	}

	victim = world;
	if (i == 10)
	{
		victim = trace_ent;
		org = trace_endpos - v_forward * 4;
	}
	else
	{
		victim = Saw_FindFallen ();
		if (victim)
			org = victim.origin - '0 0 12';
	}

	damage = 5 + random () * 5 + random () * 6;		// mean 10.5, nine or ten times a second
	if (self.waterlevel == 3)
		damage = damage * 0.7;

	if (!victim)
	{
		traceline (source, source + v_forward * SAW_REACH, FALSE, self);
		if (trace_fraction == 1)
			return FALSE;

		// Who has just died stands in the way for a moment longer, and a crucified zombie hangs there. That is meat, and no wall.
		if (Is_Flesh (trace_ent))
		{
			Saw_Blood (trace_endpos - v_forward * 4, damage);
			Saw_Grind ("weapons/saw_flesh.wav", 0.35);
			return TRUE;
		}

		// wall, door, machine
		Saw_Sparks (trace_endpos - v_forward * 2);

		// a brush entity is a door, a lift or a button: metal. The world is stone, unless the map says metal or base.
		if (trace_ent != world || world.worldtype > 0)
			Saw_Grind ("weapons/saw_metal.wav", 0.45);
		else
			Saw_Grind ("weapons/saw_stone.wav", 0.45);

		// it kicks back; the client shakes the view, as much as v_sawshake allows
		if (self.flags & FL_ONGROUND)
			self.velocity = self.velocity - v_forward * 35;
		return TRUE;
	}

	if (!(victim.flags & (FL_MONSTER | FL_CLIENT)))
	{
		if (Is_Flesh (victim))
		{	// Shub-Niggurath
			Saw_Blood (org, damage);
			Saw_Grind ("weapons/saw_flesh.wav", 0.35);
		}
		else
		{	// a button, a barrel: it can break, but it does not bleed
			Saw_Sparks (org);
			Saw_Grind ("weapons/saw_metal.wav", 0.45);
		}
		victim.deathtype = "chainsaw";
		T_Damage (victim, self, self, damage);
		return TRUE;
	}

	Saw_Blood (org, damage);
	Saw_Grind ("weapons/saw_flesh.wav", 0.35);

	// the chain drags the player in
	dir = victim.origin - self.origin;
	dir_z = 0;
	dir = normalize (dir);
	speed = self.velocity * dir;
	if ((self.flags & FL_ONGROUND) && speed < SAW_PULL)
		self.velocity = self.velocity + dir * (SAW_PULL - speed);

	if (victim.classname == "monster_zombie")
	{
		if (self.super_damage_finished > time)
			damage = damage * 4;
		Saw_Zombie (victim, damage);
		return TRUE;
	}

	// a shambler cries at every blow, so it gets three bites in one
	if (victim.classname == "monster_shambler")
	{
		victim.saw_wound = victim.saw_wound + damage;
		if (victim.saw_wound < 30)
			return TRUE;
		damage = victim.saw_wound;
		victim.saw_wound = 0;
	}

	// Quake lets a monster feel pain once a second at most. The saw hurts more, except on nightmare.
	if ((victim.flags & FL_MONSTER) && victim.max_health < 300 && victim.health < 300 && skill < 3 && random () < 0.25)
		victim.pain_finished = 0;

	// the last bite takes it apart: always the shambler, the others every second time
	if (victim.health <= damage && !victim.armorvalue)
		if (victim.classname == "monster_shambler" || random () < 0.5)
			damage = damage + 100;

	victim.deathtype = "chainsaw";
	T_Damage (victim, self, self, damage);
	return TRUE;
};

/*
===============================================================================

THE PLAYER

===============================================================================
*/

// Poses of player.mdl, counted from the $frame list in player.qc.
#define POSE_HOLD	12		// stand1: with both hands, and no axe to be seen
#define POSE_CUT1	103		// nailatt1: both arms forward, shaking
#define POSE_CUT2	104		// nailatt2

void() player_sawup2;
void() player_sawup3;
void() player_sawup4;
void() player_sawup5;
void() player_sawup6;
void() player_sawup1	=[	POSE_HOLD,		player_sawup2	] {self.weaponframe=1; self.attack_finished = time + 0.6;};
void() player_sawup2	=[	POSE_HOLD+1,	player_sawup3	] {self.weaponframe=2;};
void() player_sawup3	=[	POSE_HOLD+2,	player_sawup4	] {self.weaponframe=3;};
void() player_sawup4	=[	POSE_HOLD+3,	player_sawup5	] {self.weaponframe=4;};
void() player_sawup5	=[	POSE_HOLD+2,	player_sawup6	] {self.weaponframe=5;};
void() player_sawup6	=[	POSE_HOLD+1,	player_run		] {self.weaponframe=6;};

void() player_sawdown2;
void() player_sawdown3;
void() player_sawdown1	=[	POSE_CUT1,		player_sawdown2	] {self.weaponframe=15;};
void() player_sawdown2	=[	POSE_CUT2,		player_sawdown3	] {self.weaponframe=16;};
void() player_sawdown3	=[	POSE_HOLD,		player_run		] {self.weaponframe=17;};

// A tenth of a second of sawing.
void() Saw_Loop =
{
	local float		biting, f;

	if (!self.button0 || intermission_running || self.weapon != IT_CHAINSAW)
	{
		if (self.weapon == IT_CHAINSAW && !intermission_running)
			Saw_Engine (SAW_DOWN, "weapons/saw_down.wav", 1, 0.75);
		player_sawdown1 ();
		return;
	}

	self.show_hostile = time + 1;
	self.attack_finished = time + 0.2;

	if (self.saw_state != SAW_REV && self.saw_state != SAW_LOAD)
		Saw_Engine (SAW_REV, "weapons/saw_rev.wav", 1, SAW_REV_LEN);

	SuperDamageSound ();
	Saw_Noise ();
	biting = Saw_Bite ();
	if (biting)
	{
		self.saw_free = time + 0.25;
		if (self.saw_state != SAW_LOAD)
			Saw_Engine (SAW_LOAD, "weapons/saw_load.wav", 1, SAW_BACK_LEN);
	}
	else if (self.saw_state == SAW_LOAD && time > self.saw_free)
		Saw_Engine (SAW_REV, "weapons/saw_back.wav", 1, SAW_BACK_LEN);
	if (self.waterlevel == 3 && random () < 0.2)
		DeathBubbles (1);

	f = self.weaponframe - 7;		// four pictures in the air, four under load
	if (f >= 4)
		f = f - 4;
	f = f + 1;
	if (f < 0 || f >= 4)
		f = 0;
	if (biting)
		f = f + 4;
	self.weaponframe = f + 7;
};

void() player_saw2;
void() player_saw1	=[	POSE_CUT1,		player_saw2		] {Saw_Loop ();};
void() player_saw2	=[	POSE_CUT2,		player_saw1		] {Saw_Loop ();};

void() Saw_Attack =
{
	player_saw1 ();
};

/*QUAKED weapon_chainsaw (0 .5 .8) (-16 -16 0) (16 16 32)
{
    model({"path": "progs/g_saw.mdl", "skin": 0, "frame": 0});
}
The saw to pick up, for maps that take the first one away.
*/
void() weapon_chainsaw =
{
	if (deathmatch_no_weapons_on_map ())
		return;

	setmodel (self, "progs/g_saw.mdl");		// precached for every map, see Saw_Precache
	self.weapon = IT_CHAINSAW;
	self.netname = LOC_WEAPON_NAME_CHAINSAW;
	self.touch = weapon_touch;
	setsize (self, '-16 -16 0', '16 16 56');
	StartItem ();
};

// impulse 210
void() Saw_PlaceCommand =
{
	local entity	oself;

	if (deathmatch || coop)
		return;

	makevectors2 (self.angles);
	traceline (self.origin, self.origin + v_forward * 80, TRUE, self);

	oself = self;
	self = spawn ();
	setorigin (self, trace_endpos - v_forward * 20);
	self.classname = "weapon_chainsaw";
	weapon_chainsaw ();
	self = oself;
};
