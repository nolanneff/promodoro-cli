This file captures my thought process while developing the Pomodoro-timer app. I’ve experimented with several display methods, mainly to learn rather than to keep the code simple.

    Child processes & Windows API

        I learned how to spawn a child process via the Windows API so the timer could detach from the terminal, let me run other commands, then re-attach when finished.

        Linux would simplify this, but the Windows approach required verbose code and had edge-cases—especially flushing the input buffer after reattachment, which never behaved as desired.

    Toast notifications

        Toasts work and don’t block the console, but they’re not ideal: I’d prefer an always-visible timer.

        When I launch the timer without awaiting the child, I can still type commands. The timer becomes a zombie, but I terminate it with the stop subcommand by killing every child process that matches its name. It’s clunky, yet functional.

    Why the complexity?

        The whole project is a learning exercise; I’ve wanted hands-on experience with spawning child processes from a terminal app.

    Next steps

        To reduce complexity, I might open the timer in a separate pane or window—e.g., with the WezTerm multiplexer—instead of spawning a child process or stick to the toast. I haven’t committed to a direction yet.

Status: June 3, 2025.