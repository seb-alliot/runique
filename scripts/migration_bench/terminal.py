"""Une commande lancée dans un vrai terminal, pour répondre à ses questions."""
import fcntl
import os
import pty
import re
import select
import signal
import struct
import termios
import time

ANSI = re.compile(r"\x1b\[[0-9;?]*[A-Za-z]|\r")
SILENCE = 240

ENTER = b"\r"
UP = b"\x1b[A"
DOWN = b"\x1b[B"
CTRL_C = b"\x03"
BACKSPACE = b"\x7f"


def run(command, folder, env, answer):
    """La sortie et le code de `command`.

    `answer(question, shown)` rend les touches à envoyer, ou None tant que
    l'écran n'est pas complet ; `shown` est ce qui s'est affiché depuis la
    dernière réponse.
    """
    pid, fd = pty.fork()
    if pid == 0:
        os.chdir(folder)
        os.execvpe(command[0], command, env)
    # Large : une question coupée en deux lignes ne serait pas reconnue.
    fcntl.ioctl(fd, termios.TIOCSWINSZ, struct.pack("HHHH", 50, 400, 0, 0))
    out, answered, last = "", 0, time.monotonic()
    while True:
        ready, _, _ = select.select([fd], [], [], 0.12)
        if ready:
            try:
                read = os.read(fd, 65536)
            except OSError:
                break
            if not read:
                break
            out += read.decode(errors="replace")
            last = time.monotonic()
            continue
        shown = ANSI.sub("", out[answered:])
        questions = [line[2:] for line in shown.splitlines() if line.startswith("? ")]
        keys = answer(questions[-1], shown) if questions else None
        if keys is not None:
            answered = len(out)
            os.write(fd, keys)
            last = time.monotonic()
        elif time.monotonic() - last > SILENCE:
            os.kill(pid, signal.SIGKILL)
            out += f"\n[banc] arrêté après {SILENCE} s sans réponse"
            break
    _, status = os.waitpid(pid, 0)
    os.close(fd)
    return ANSI.sub("", out), os.waitstatus_to_exitcode(status)
