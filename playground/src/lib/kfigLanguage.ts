import { StreamLanguage } from "@codemirror/language";
import { tags as t } from "@lezer/highlight";

/** Token rules aligned with kfig-rs/kfig-core/src/lex.rs TOK regex */
const WS = /^\s+/;
const NUM = /^(?:\d+\.\d*|\.\d+|\d+)/;
const STR = /^"(?:[^"\\]|\\.)*"/;
const ID = /^[A-Za-z_\u0370-\u03ff][A-Za-z0-9_\u0370-\u03ff]*'*/;
const OP =
  /^(?:<=|>=|!=|==|\.\.|[\-+*/^(),=<>\[\]:;\u00b0\u2220\u27c2\u2225~])/;

export const kfigLanguage = StreamLanguage.define({
  token(stream) {
    if (stream.eatSpace()) return null;
    const rest = stream.string.slice(stream.pos);
    let m: RegExpMatchArray | null;
    if ((m = rest.match(WS))) {
      stream.pos += m[0].length;
      return null;
    }
    if ((m = rest.match(NUM))) {
      stream.pos += m[0].length;
      return "number";
    }
    if ((m = rest.match(STR))) {
      stream.pos += m[0].length;
      return "string";
    }
    if ((m = rest.match(ID))) {
      stream.pos += m[0].length;
      return "variableName";
    }
    if ((m = rest.match(OP))) {
      stream.pos += m[0].length;
      return "operator";
    }
    stream.next();
    return null;
  },
  tokenTable: {
    number: t.number,
    string: t.string,
    variableName: t.variableName,
    operator: t.operator,
  },
});