# Project Status Update: June 3, 2025

This file captures my thought process while developing the Pomodoro-timer app. I’ve experimented with several display methods, mainly to learn rather than to keep the code simple.

### Child processes & Windows API

-   I learned how to spawn a child process via the Windows API so the timer could detach from the terminal, let me run other commands, then re-attach when finished.
-   Linux would simplify this, but the Windows approach required verbose code and had edge-cases—especially flushing the input buffer after reattachment, which never behaved as desired.

### Toast notifications

-   Toasts work and don’t block the console, but they’re not ideal: I’d prefer an always-visible timer.
-   When I launch the timer without awaiting the child, I can still type commands. The timer becomes a zombie, but I terminate it with the `stop` subcommand by killing every child process that matches its name. It’s clunky, yet functional.

### Why the complexity?

-   The whole project is a learning exercise; I’ve wanted hands-on experience with spawning child processes from a terminal app.

### Next steps

-   To reduce complexity, I might open the timer in a separate pane or window—e.g., with the WezTerm multiplexer—instead of spawning a child process or stick to the toast. I haven’t committed to a direction yet.

# Project Status Update: June 6, 2025

This update outlines recent development decisions for the Pomodoro-timer application, focusing on simplification and improved user interaction.

### Execution Strategy

-   I will no longer run the timer as a detached process (via API calls) that reattaches to the console.
-   The application will now run directly in the foreground, blocking the active terminal thread. This simplifies the architecture, and the use of a terminal multiplexer (like WezTerm) makes the inability to input other commands in the same pane a non-issue.

### Notifications

-   I am moving away from toast notifications.
-   The plan is to implement sound notifications instead. This will be more effective if the user is not actively viewing the console.

### Refactoring and New Features

-   The entire program has been refactored to incorporate more interactive terminal modules, making it easier for users to change settings.
-   The progress bar is now working correctly. I had to implement some manual code to handle `Ctrl+C` gracefully, as the original package had limitations ("jank"). The application now outputs the cycle count when the user quits with `Ctrl+C`.
-   Command parsing still needs to be refactored to remove the ability to change times via commands, as this will be handled exclusively through the new settings command.

### Next Steps

-   The immediate focus will be on implementing a sound manager. I will likely use a package like `beep` or a similar alternative to abstract away lower-level audio handling.