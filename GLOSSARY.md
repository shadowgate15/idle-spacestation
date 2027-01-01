# Idle Spacestation

An incremental game in which the player is a space station that balances its systems and grows until it can launch another.

## Language

**Station**:
A space station with its own power, services and crew. The player is the station's controlling intelligence, not a person aboard it.
_Avoid_: Base, outpost, commander

**Power**:
The shared supply that every service draws on, measured as a rate rather than an amount: what goes unused is not kept. It is not itself a service.
_Avoid_: Energy, electricity

**Reactor**:
The source of a station's power. It is not a service, and its output is held back when cooling falls short.
_Avoid_: Generator, power plant

**Materials**:
The stockpiled resource, produced by fabrication, that a station spends to grow.
_Avoid_: Money, credits, currency, resources

**Service**:
A station function that consumes power and other inputs to provide something the station needs, such as life support, cooling or fabrication. Construction is the exception: what it provides is a new station.
_Avoid_: System, module, building

**Cooling**:
The service that carries heat away from the reactor so it can reach full output.

**Life support**:
The service that provides room for crew.
_Avoid_: Housing, habitat

**Fabrication**:
The service that produces materials.
_Avoid_: Factory, mining, production

**Construction**:
The service that builds a new station, one stage at a time. Between stages it needs nothing.
_Avoid_: Shipyard, assembly

**Stage**:
One part of a new station that construction builds: its frame, reactor, life support or fabrication. It is paid for in materials when the player starts it, and then takes hours of work.
_Avoid_: Phase, step, project

**Crew**:
The people aboard a station, counted as a headcount rather than as individuals. They staff services and depend on them.
_Avoid_: Population, workers, colonists

**Efficiency**:
How fully a service is running, set by whichever of its needs is worst met.
_Avoid_: Productivity, uptime

**Upgrade**:
A permanent, repeatable increase in what one part of a station can do, paid for in materials. It also raises what that part needs from the rest of the station.
_Avoid_: Research, tech, build

**Automation**:
A task the player used to do by hand that the station now does by itself, bought once with materials. It takes over the doing and leaves every real choice to the player.
_Avoid_: Bot, manager, autopilot

**Balance**:
The degree to which a station's power, services and crew meet each other's needs, expressed as the average efficiency of the services that are online, construction only while a stage is under way. Poor balance makes a station inefficient but never causes loss.

**Absence**:
A stretch of time when the game was closed, the computer was asleep or the station was on its way from another device. The station runs through it just as it does while the player is there.
_Avoid_: Offline time, idle time

**Hum**:
The continuous sound of a station, in which its reactor and each online service has a voice, construction only while a stage is under way. A part that falls short drifts out of tune, so the hum is even only in full balance.
_Avoid_: Music, soundtrack, ambience

**Launch**:
The moment a finished new station leaves the one that built it, when the player chooses. It is the culmination of a station's growth, and the older station carries on afterwards.
_Avoid_: Prestige, reset, ascend

**Solar System**:
The place where a station is located, with effects that change how the station must be balanced.
_Avoid_: Map, level, sector

**Network**:
All of the player's stations taken together.
_Avoid_: Fleet, empire
