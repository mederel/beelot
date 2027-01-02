// The app is older than the server's minimum (US-317): set by the API client when a request answers 426, and the page then
// shows the update screen instead of the game.
export const appUpdate = $state({ required: false, minVersion: "" });
