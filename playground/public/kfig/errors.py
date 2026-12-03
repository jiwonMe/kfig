class KFigError(Exception):
    """An error with a line number and a fix-it hint, phrased for an LLM to act on."""
    def __init__(self, line, msg, hint=None):
        self.line, self.msg, self.hint = line, msg, hint
        super().__init__(self.format())
    def format(self):
        s = (f"line {self.line}: " if self.line else "") + self.msg
        if self.hint: s += f"\n  hint: {self.hint}"
        return s
