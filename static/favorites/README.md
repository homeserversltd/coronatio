# Coronatio favorite/starred-tab projection

Coronatio reads the appliance's default tab from `homeserver.json`. That default is distinct from the browser's local favorite.

The original Flask/React interface used `/api/get_starred_tab` and `/api/set_starred_tab` to read and update the favorite. Only one visible, non-admin tab can be starred at a time.

In `homeserver.json`, `tabs.starred` selects the default route, while `tabs.<tab>.config` and `tabs.<tab>.visibility` define tab access and visibility. `/api/favorites` and `/api/get_starred_tab` expose that configuration.
