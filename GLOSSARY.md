# Idle Spacestation

An incremental game in which the player is a space station that balances its systems and grows until it can launch another.

## Language

**Station**:
A space station with its own power, services and crew. The player is the station's controlling intelligence, not a person aboard it.
_Avoid_: Base, outpost, commander

**Power**:
The shared supply that every service draws on. It is not itself a service.
_Avoid_: Energy, electricity

**Service**:
A station function that consumes power and other inputs to provide something the station needs, such as life support, cooling, fabrication or docking.
_Avoid_: System, module, building

**Crew**:
The people aboard a station, counted as a headcount rather than as individuals. They staff services and depend on them.
_Avoid_: Population, workers, colonists

**Balance**:
The degree to which a station's power, services and crew meet each other's needs. Poor balance makes a station inefficient but never causes loss.

**Launch**:
The creation of a new station by an existing one, and the culmination of a station's growth.
_Avoid_: Prestige, reset, ascend

**Solar System**:
The place where a station is located, with effects that change how the station must be balanced.
_Avoid_: Map, level, sector

**Network**:
All of the player's stations taken together.
_Avoid_: Fleet, empire
