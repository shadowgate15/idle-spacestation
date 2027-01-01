# File storage

Keeps the station and the player's settings in files, for the platforms that have them: desktop and mobile. It implements the `Storage` that [`session`](../session) defines. A station that can't be used is set aside beside the others, as `station-damaged-<milliseconds since 1970>.json`. Each platform says which folder to use, and when the game may be about to close.
