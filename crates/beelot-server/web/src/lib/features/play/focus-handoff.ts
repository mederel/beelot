// Continue hands the focus to the setup's heading (US-268): only a step the player took moves it.
let asked = false;
export const askFocus = () => {
  asked = true;
};
export const takeFocus = () => {
  const was = asked;
  asked = false;
  return was;
};
