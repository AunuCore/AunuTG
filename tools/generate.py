#!/usr/bin/env python3
"""Generate AunuTG Rust types + method builders from the Telegram Bot API spec.

Source spec: tools/botapi-10.5.json (PaulSonOfLars/telegram-bot-api-spec,
which mirrors https://core.telegram.org/bots/api).

Outputs:
  src/types.rs   — every Bot API type (426) as Rust structs/enums
  src/methods.rs — a builder for every Bot API method (194) + Bot entry points

Run: python3 tools/generate.py && cargo fmt
"""
import json, re, sys
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
spec = json.load(open(ROOT / "tools/botapi-10.5.json"))
TYPES = spec["types"]
METHODS = spec["methods"]

KEYWORDS = {
    "type", "ref", "box", "move", "match", "loop", "async", "await", "crate",
    "self", "super", "where", "fn", "let", "mut", "pub", "impl", "trait",
    "struct", "enum", "const", "static", "unsafe", "dyn", "abstract", "become",
    "do", "final", "macro", "override", "priv", "typeof", "unsized", "virtual",
    "yield", "try", "gen", "in", "for", "if", "else", "return", "break",
    "continue", "while", "as", "use", "mod", "true", "false",
}

def field_ident(name):
    return name + "_" if name in KEYWORDS else name

def pascal(s):
    return "".join(part.capitalize() for part in s.split("_") if part)

def snake(method):
    out = []
    for i, ch in enumerate(method):
        if ch.isupper() and i > 0:
            out.append("_")
        out.append(ch.lower())
    return "".join(out)

def doc(text, indent=""):
    if not text:
        return ""
    if isinstance(text, list):
        text = " ".join(text)
    text = text.replace("[", "(").replace("]", ")").replace("\n", " ").strip()
    lines, cur = [], ""
    for word in text.split():
        if len(cur) + len(word) + 1 > 100:
            lines.append(cur)
            cur = word
        else:
            cur = f"{cur} {word}".strip()
    if cur:
        lines.append(cur)
    return "".join(f"{indent}/// {line}\n" for line in lines)

CONST_RE = re.compile(r'(?:always|must be)\s*[“"”\']?([a-z0-9_]+)')

def discriminator_constant(field):
    m = CONST_RE.search(field.get("description") or "")
    return m.group(1) if m else None

def required_count(type_name):
    return sum(1 for f in TYPES[type_name].get("fields") or [] if f.get("required"))

# --- union classification ---------------------------------------------------
def classify_union(name):
    """Returns ('tagged', field, {subtype: value}) or ('untagged', None, None)."""
    subs = TYPES[name].get("subtypes") or []
    if name in ("MaybeInaccessibleMessage", "RichText"):
        return ("manual", None, None)
    real_subs = [s for s in subs if s in TYPES]
    if len(real_subs) != len(subs):
        return ("untagged", None, None)
    common = None
    for s in real_subs:
        fields = {f["name"] for f in TYPES[s].get("fields") or []}
        common = fields if common is None else common & fields
    for field_name in sorted(common or []):
        values = {}
        ok = True
        for s in real_subs:
            f = next(f for f in TYPES[s]["fields"] if f["name"] == field_name)
            v = discriminator_constant(f)
            if v is None or v in values.values():
                ok = False
                break
            values[s] = v
        if ok:
            return ("tagged", field_name, values)
    return ("untagged", None, None)

UNIONS = {name: classify_union(name) for name, t in TYPES.items() if t.get("subtypes")}
TAGGED_SUBTYPES = {}   # subtype -> (union, tag_field, tag_value)
for union, (kind, field, values) in UNIONS.items():
    if kind == "tagged":
        for sub, value in values.items():
            TAGGED_SUBTYPES[sub] = (union, field, value)

# --- type mapping -----------------------------------------------------------
def base_type(spec_type):
    """Maps one spec type string to a Rust type (no Option wrapping)."""
    if spec_type.startswith("Array of "):
        return f"Vec<{base_type(spec_type[len('Array of '):])}>"
    return {
        "Integer": "i64",
        "Float": "f64",
        "String": "String",
        "Boolean": "bool",
        "InputFile": "InputFile",
    }.get(spec_type, spec_type)

def multi_type_name(parent, field_name, type_list):
    """Returns Rust type for a field/param with multiple spec types."""
    if set(type_list) == {"Integer", "String"}:
        return "ChatId"
    if set(type_list) == {"InlineKeyboardMarkup", "ReplyKeyboardMarkup", "ReplyKeyboardRemove", "ForceReply"}:
        return "ReplyMarkup"
    if "InputFile" in type_list:
        return "InputFile"
    # Arrays of subtypes of one union -> Vec<Union> (e.g. sendMediaGroup media).
    if all(x.startswith("Array of ") for x in type_list):
        inners = [x[len("Array of "):] for x in type_list]
        candidates = [
            union for union in UNIONS
            if set(inners) <= set(TYPES[union].get("subtypes") or [])
        ]
        if candidates:
            best = min(candidates, key=lambda u: len(TYPES[u].get("subtypes") or []))
            return f"Vec<{best}>"
    # Try tagged: common field with unique constants across listed types.
    if all(t in TYPES for t in type_list):
        common = None
        for t in type_list:
            fields = {f["name"] for f in TYPES[t].get("fields") or []}
            common = fields if common is None else common & fields
        for field_name_c in sorted(common or []):
            values = {}
            ok = True
            for t in type_list:
                f = next(f for f in TYPES[t]["fields"] if f["name"] == field_name_c)
                v = discriminator_constant(f)
                if v is None or v in values.values():
                    ok = False
                    break
                values[t] = v
            if ok:
                enum_name = f"{parent}{pascal(field_name)}"
                MULTI_ENUMS[enum_name] = ("tagged", field_name_c, values)
                return enum_name
    enum_name = f"{parent}{pascal(field_name)}"
    MULTI_ENUMS[enum_name] = ("untagged", None, type_list)
    return enum_name

MULTI_ENUMS = {}

def field_rust_type(parent, field):
    type_list = field.get("types") or []
    if len(type_list) == 1:
        return base_type(type_list[0])
    return multi_type_name(parent, field["name"], type_list)

# --- cycle detection for Box ------------------------------------------------
def field_edges(type_name):
    edges = set()
    for f in TYPES[type_name].get("fields") or []:
        for t in f.get("types") or []:
            if t.startswith("Array of "):
                continue
            if t in TYPES:
                edges.add(t)
    return edges

GRAPH = {name: field_edges(name) for name in TYPES}
for union, (kind, _, _) in UNIONS.items():
    for sub in TYPES[union].get("subtypes") or []:
        if sub in TYPES:
            GRAPH.setdefault(union, set()).add(sub)

def sccs(graph):
    index_counter = [0]
    stack, lowlink, index, on_stack = [], {}, {}, {}
    result = []
    sys.setrecursionlimit(100000)
    def strongconnect(v):
        index[v] = lowlink[v] = index_counter[0]
        index_counter[0] += 1
        stack.append(v)
        on_stack[v] = True
        for w in graph.get(v, []):
            if w not in index:
                strongconnect(w)
                lowlink[v] = min(lowlink[v], lowlink[w])
            elif on_stack.get(w):
                lowlink[v] = min(lowlink[v], index[w])
        if lowlink[v] == index[v]:
            comp = []
            while True:
                w = stack.pop()
                on_stack[w] = False
                comp.append(w)
                if w == v:
                    break
            result.append(comp)
    for v in graph:
        if v not in index:
            strongconnect(v)
    return result

SCC_OF = {}
for comp in sccs(GRAPH):
    if len(comp) > 1 or (len(comp) == 1 and comp[0] in GRAPH.get(comp[0], set())):
        for member in comp:
            SCC_OF[member] = frozenset(comp)

# --- size estimation for boxing large fields --------------------------------
PRIMITIVE_SIZES = {"Integer": 8, "Float": 8, "String": 24, "Boolean": 8, "InputFile": 48}
HAND_SIZES = {"ChatId": 32, "ParseMode": 8, "InputFile": 48, "RichText": 16,
              "MaybeInaccessibleMessage": 16, "MessageOrBool": 16}

def est_size(spec_type, sizes):
    if spec_type.startswith("Array of "):
        return 24
    if spec_type in PRIMITIVE_SIZES:
        return PRIMITIVE_SIZES[spec_type]
    if spec_type in HAND_SIZES:
        return HAND_SIZES[spec_type]
    return sizes.get(spec_type, 64)

def compute_sizes():
    sizes = {}
    for _ in range(60):
        changed = False
        for name, tdef in TYPES.items():
            if name in HAND_SIZES or name == "InputFile":
                continue
            subs = tdef.get("subtypes") or []
            if subs:
                best = 8
                for s in subs:
                    if s in TYPES:
                        best = max(best, sizes.get(s, 64))
                    else:
                        best = max(best, est_size(s, sizes))
                new = best + 8
            else:
                total = 0
                for f in tdef.get("fields") or []:
                    ft = f.get("types") or []
                    if len(ft) == 1:
                        s = est_size(ft[0], sizes)
                    elif set(ft) == {"Integer", "String"}:
                        s = 32
                    elif "InputFile" in ft:
                        s = 48
                    else:
                        s = max(est_size(x, sizes) for x in ft) + 8
                    if needs_box_raw(name, ft, sizes):
                        s = 8
                    total += s if f.get("required") else s + 8
                new = max(total, 8)
            if sizes.get(name) != new:
                sizes[name] = new
                changed = True
        if not changed:
            break
    return sizes

BOX_THRESHOLD = 256

def needs_box_raw(containing, spec_types, sizes):
    comp = SCC_OF.get(containing)
    for t in spec_types:
        if t.startswith("Array of "):
            continue
        if comp and t in comp:
            return True
        if est_size(t, sizes) > BOX_THRESHOLD:
            return True
    return False

SIZES = compute_sizes()

def needs_box(containing, rust_type, spec_types):
    if rust_type.startswith("Vec<"):
        return False
    return needs_box_raw(containing, spec_types, SIZES)

# --- struct generation ------------------------------------------------------
def gen_struct(name, fields, skip_field=None, constants=None):
    """Generates a struct + new() constructor. constants: {field: value} auto-set."""
    constants = constants or {}
    out = []
    out.append(doc(TYPES[name].get("description") or "", ""))
    out.append("#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]\n")
    out.append(f"pub struct {name} {{\n")
    for f in fields:
        if f["name"] == skip_field:
            continue
        rust = field_rust_type(name, f)
        boxed = needs_box(name, rust, f.get("types") or [])
        if boxed:
            rust = f"Box<{rust}>"
        ident = field_ident(f["name"])
        out.append(doc(f.get("description") or "", "\t"))
        if f.get("required"):
            if ident != f["name"]:
                out.append(f'\t#[serde(rename = "{f["name"]}")]' + "\n")
            out.append(f"\tpub {ident}: {rust},\n")
        else:
            out.append(f'\t#[serde(default, skip_serializing_if = "Option::is_none"{", rename = " + chr(34) + f["name"] + chr(34) if ident != f["name"] else ""})]\n')
            out.append(f"\tpub {ident}: Option<{rust}>,\n")
    out.append("}\n\n")
    # new() constructor from required fields (constants auto-set)
    args, inits = [], []
    for f in fields:
        if f["name"] == skip_field:
            continue
        ident = field_ident(f["name"])
        if f["name"] in constants:
            value = f'"{constants[f["name"]]}".to_owned()'
            if not f.get("required"):
                value = f"Some({value})"
            inits.append(f"{ident}: {value}")
        elif f.get("required"):
            rust = field_rust_type(name, f)
            arg_t = {"String": "impl Into<String>", "ChatId": "impl Into<ChatId>"}.get(rust, rust)
            expr = f"{ident}.into()" if rust in ("String", "ChatId") else ident
            if needs_box(name, rust, f.get("types") or []):
                args.append(f"{ident}: {arg_t}")
                inits.append(f"{ident}: Box::new({expr})")
            else:
                args.append(f"{ident}: {arg_t}")
                inits.append(f"{ident}: {expr}" if expr != ident else ident)
        else:
            inits.append(f"{ident}: None")
    out.append(f"impl {name} {{\n")
    out.append(f"\t/// Creates a `{name}` with its required fields set.\n")
    out.append(f"\tpub fn new({', '.join(args)}) -> Self {{\n")
    out.append(f"\t\tSelf {{ {', '.join(inits)} }}\n")
    out.append("\t}\n}\n\n")
    return "".join(out)

def gen_tagged_union(name, tag_field, values):
    out = []
    out.append(doc(TYPES[name].get("description") or "", ""))
    out.append("#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]\n")
    out.append(f'#[serde(tag = "{tag_field}")]\n')
    out.append(f"pub enum {name} {{\n")
    for sub in TYPES[name]["subtypes"]:
        value = values[sub]
        variant = pascal(value)
        out.append(doc(TYPES[sub].get("description") or "", "\t"))
        out.append(f'\t#[serde(rename = "{value}")]\n')
        fields = [f for f in TYPES[sub].get("fields") or [] if f["name"] != tag_field]
        if not fields:
            out.append(f"\t{variant},\n")
            continue
        out.append(f"\t{variant} {{\n")
        for f in fields:
            rust = field_rust_type(sub, f)
            if needs_box(sub, rust, f.get("types") or []):
                rust = f"Box<{rust}>"
            ident = field_ident(f["name"])
            out.append(doc(f.get("description") or "", "\t\t"))
            if f.get("required"):
                if ident != f["name"]:
                    out.append(f'\t\t#[serde(rename = "{f["name"]}")]' + "\n")
                out.append(f"\t\t{ident}: {rust},\n")
            else:
                rename = f', rename = "{f["name"]}"' if ident != f["name"] else ""
                out.append(f'\t\t#[serde(default, skip_serializing_if = "Option::is_none"{rename})]\n')
                out.append(f"\t\t{ident}: Option<{rust}>,\n")
        out.append("\t},\n")
    out.append("}\n\n")
    return "".join(out)

def gen_untagged_union(name, type_list):
    out = []
    out.append(doc((TYPES.get(name) or {}).get("description") or "", ""))
    out.append("#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]\n")
    out.append("#[serde(untagged)]\n")
    out.append(f"pub enum {name} {{\n")
    ordered = sorted(type_list, key=lambda t: (-required_count(t) if t in TYPES else 0, t))
    for t in ordered:
        if t in TYPES:
            out.append(f"\t{t}(Box<{t}>),\n")
        else:
            variant = t
            while variant.startswith("Array of "):
                variant = variant[len("Array of "):]
            out.append(f"\t{variant}({base_type(t)}),\n")
    out.append("}\n\n")
    return "".join(out)

MANUAL_TYPES = '''
/// A message that may be inaccessible to the bot (deleted or too old).
#[derive(Debug, Clone, PartialEq)]
pub enum MaybeInaccessibleMessage {
	Message(Box<Message>),
	Inaccessible(InaccessibleMessage),
}

impl Serialize for MaybeInaccessibleMessage {
	fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
		match self {
			MaybeInaccessibleMessage::Message(message) => message.serialize(serializer),
			MaybeInaccessibleMessage::Inaccessible(message) => message.serialize(serializer),
		}
	}
}

impl<'de> Deserialize<'de> for MaybeInaccessibleMessage {
	fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
		let value = serde_json::Value::deserialize(deserializer)?;
		let inaccessible = value.get("date").and_then(serde_json::Value::as_i64) == Some(0);
		if inaccessible {
			serde_json::from_value(value)
				.map(MaybeInaccessibleMessage::Inaccessible)
				.map_err(serde::de::Error::custom)
		} else {
			serde_json::from_value(value)
				.map(|message| MaybeInaccessibleMessage::Message(Box::new(message)))
				.map_err(serde::de::Error::custom)
		}
	}
}

/// Rich text: a plain string, a list of rich text parts, or a styled object.
#[derive(Debug, Clone, PartialEq)]
pub enum RichText {
	Text(String),
	List(Vec<RichText>),
	Bold(Box<RichTextBold>),
	Italic(Box<RichTextItalic>),
	Underline(Box<RichTextUnderline>),
	Strikethrough(Box<RichTextStrikethrough>),
	Spoiler(Box<RichTextSpoiler>),
	DateTime(Box<RichTextDateTime>),
	TextMention(Box<RichTextTextMention>),
	Subscript(Box<RichTextSubscript>),
	Superscript(Box<RichTextSuperscript>),
	Marked(Box<RichTextMarked>),
	Code(Box<RichTextCode>),
	CustomEmoji(Box<RichTextCustomEmoji>),
	MathematicalExpression(Box<RichTextMathematicalExpression>),
	Url(Box<RichTextUrl>),
	EmailAddress(Box<RichTextEmailAddress>),
	PhoneNumber(Box<RichTextPhoneNumber>),
	BankCardNumber(Box<RichTextBankCardNumber>),
	TonAddress(Box<RichTextTonAddress>),
	Mention(Box<RichTextMention>),
	Hashtag(Box<RichTextHashtag>),
	Cashtag(Box<RichTextCashtag>),
	BotCommand(Box<RichTextBotCommand>),
	Button(Box<RichTextButton>),
	Anchor(Box<RichTextAnchor>),
	AnchorLink(Box<RichTextAnchorLink>),
	Reference(Box<RichTextReference>),
	ReferenceLink(Box<RichTextReferenceLink>),
}

impl Serialize for RichText {
	fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
		match self {
			RichText::Text(text) => serializer.serialize_str(text),
			RichText::List(list) => list.serialize(serializer),
			RichText::Bold(v) => v.serialize(serializer),
			RichText::Italic(v) => v.serialize(serializer),
			RichText::Underline(v) => v.serialize(serializer),
			RichText::Strikethrough(v) => v.serialize(serializer),
			RichText::Spoiler(v) => v.serialize(serializer),
			RichText::DateTime(v) => v.serialize(serializer),
			RichText::TextMention(v) => v.serialize(serializer),
			RichText::Subscript(v) => v.serialize(serializer),
			RichText::Superscript(v) => v.serialize(serializer),
			RichText::Marked(v) => v.serialize(serializer),
			RichText::Code(v) => v.serialize(serializer),
			RichText::CustomEmoji(v) => v.serialize(serializer),
			RichText::MathematicalExpression(v) => v.serialize(serializer),
			RichText::Url(v) => v.serialize(serializer),
			RichText::EmailAddress(v) => v.serialize(serializer),
			RichText::PhoneNumber(v) => v.serialize(serializer),
			RichText::BankCardNumber(v) => v.serialize(serializer),
			RichText::TonAddress(v) => v.serialize(serializer),
			RichText::Mention(v) => v.serialize(serializer),
			RichText::Hashtag(v) => v.serialize(serializer),
			RichText::Cashtag(v) => v.serialize(serializer),
			RichText::BotCommand(v) => v.serialize(serializer),
			RichText::Button(v) => v.serialize(serializer),
			RichText::Anchor(v) => v.serialize(serializer),
			RichText::AnchorLink(v) => v.serialize(serializer),
			RichText::Reference(v) => v.serialize(serializer),
			RichText::ReferenceLink(v) => v.serialize(serializer),
		}
	}
}

impl<'de> Deserialize<'de> for RichText {
	fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
		let value = serde_json::Value::deserialize(deserializer)?;
		match &value {
			serde_json::Value::String(text) => Ok(RichText::Text(text.clone())),
			serde_json::Value::Array(_) => serde_json::from_value(value)
				.map(RichText::List)
				.map_err(serde::de::Error::custom),
			serde_json::Value::Object(map) => {
				let kind = map.get("type").and_then(serde_json::Value::as_str).unwrap_or_default();
				macro_rules! variant {
					($name:ident, $ty:ty) => {
						serde_json::from_value(value)
							.map(|v| RichText::$name(Box::new(v)))
							.map_err(serde::de::Error::custom)
					};
				}
				match kind {
					"bold" => variant!(Bold, RichTextBold),
					"italic" => variant!(Italic, RichTextItalic),
					"underline" => variant!(Underline, RichTextUnderline),
					"strikethrough" => variant!(Strikethrough, RichTextStrikethrough),
					"spoiler" => variant!(Spoiler, RichTextSpoiler),
					"date_time" => variant!(DateTime, RichTextDateTime),
					"text_mention" => variant!(TextMention, RichTextTextMention),
					"subscript" => variant!(Subscript, RichTextSubscript),
					"superscript" => variant!(Superscript, RichTextSuperscript),
					"marked" => variant!(Marked, RichTextMarked),
					"code" => variant!(Code, RichTextCode),
					"custom_emoji" => variant!(CustomEmoji, RichTextCustomEmoji),
					"mathematical_expression" => variant!(MathematicalExpression, RichTextMathematicalExpression),
					"url" => variant!(Url, RichTextUrl),
					"email_address" => variant!(EmailAddress, RichTextEmailAddress),
					"phone_number" => variant!(PhoneNumber, RichTextPhoneNumber),
					"bank_card_number" => variant!(BankCardNumber, RichTextBankCardNumber),
					"ton_address" => variant!(TonAddress, RichTextTonAddress),
					"mention" => variant!(Mention, RichTextMention),
					"hashtag" => variant!(Hashtag, RichTextHashtag),
					"cashtag" => variant!(Cashtag, RichTextCashtag),
					"bot_command" => variant!(BotCommand, RichTextBotCommand),
					"button" => variant!(Button, RichTextButton),
					"anchor" => variant!(Anchor, RichTextAnchor),
					"anchor_link" => variant!(AnchorLink, RichTextAnchorLink),
					"reference" => variant!(Reference, RichTextReference),
					"reference_link" => variant!(ReferenceLink, RichTextReferenceLink),
					other => Err(serde::de::Error::custom(format!("unknown RichText type: {other}"))),
				}
			}
			_ => Err(serde::de::Error::custom("RichText must be a string, array, or object")),
		}
	}
}
'''

HAND_PREAMBLE = '''//! Typed models for the Telegram Bot API.
//!
//! This module is generated from the official Bot API specification by
//! `tools/generate.py` — every type and field mirrors the Bot API JSON.
//! Unknown future fields are ignored during deserialization, so new Bot API
//! releases do not break existing code. Hand-written convenience helpers live
//! in [`crate::helpers`].

use serde::{Deserialize, Serialize};
use std::fmt;
use std::path::PathBuf;

/// Identifier of a chat: a numeric id or a public `@username`.
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(untagged)]
pub enum ChatId {
	Id(i64),
	Username(String),
}

impl From<i64> for ChatId {
	fn from(id: i64) -> Self {
		ChatId::Id(id)
	}
}

impl From<i32> for ChatId {
	fn from(id: i32) -> Self {
		ChatId::Id(i64::from(id))
	}
}

impl From<&str> for ChatId {
	fn from(value: &str) -> Self {
		if let Ok(id) = value.parse::<i64>() {
			ChatId::Id(id)
		} else {
			ChatId::Username(value.to_owned())
		}
	}
}

impl From<String> for ChatId {
	fn from(value: String) -> Self {
		ChatId::from(value.as_str())
	}
}

impl fmt::Display for ChatId {
	fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
		match self {
			ChatId::Id(id) => write!(f, "{id}"),
			ChatId::Username(name) => write!(f, "{name}"),
		}
	}
}

/// Formatting mode for message text.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum ParseMode {
	#[serde(rename = "HTML")]
	Html,
	#[serde(rename = "Markdown")]
	Markdown,
	#[serde(rename = "MarkdownV2")]
	MarkdownV2,
}

impl ParseMode {
	/// The wire value sent to Telegram.
	pub fn as_str(&self) -> &'static str {
		match self {
			ParseMode::Html => "HTML",
			ParseMode::Markdown => "Markdown",
			ParseMode::MarkdownV2 => "MarkdownV2",
		}
	}
}

/// A file to send: an existing `file_id`, a public URL, raw bytes, or a local path.
#[derive(Debug, Clone, PartialEq)]
pub enum InputFile {
	FileId(String),
	Url(String),
	Bytes { bytes: Vec<u8>, file_name: String },
	Path(PathBuf),
}

impl InputFile {
	pub fn file_id(id: impl Into<String>) -> Self {
		InputFile::FileId(id.into())
	}

	pub fn url(url: impl Into<String>) -> Self {
		InputFile::Url(url.into())
	}

	pub fn bytes(bytes: Vec<u8>, file_name: impl Into<String>) -> Self {
		InputFile::Bytes { bytes, file_name: file_name.into() }
	}

	pub fn path(path: impl Into<PathBuf>) -> Self {
		InputFile::Path(path.into())
	}

	/// True when the file must be uploaded as multipart form data.
	pub fn needs_upload(&self) -> bool {
		matches!(self, InputFile::Bytes { .. } | InputFile::Path(_))
	}
}

impl Serialize for InputFile {
	fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
		match self {
			InputFile::FileId(value) | InputFile::Url(value) => serializer.serialize_str(value),
			InputFile::Bytes { .. } | InputFile::Path(_) => serializer.serialize_str("attach://file"),
		}
	}
}

impl<'de> Deserialize<'de> for InputFile {
	fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
		let value = String::deserialize(deserializer)?;
		Ok(InputFile::FileId(value))
	}
}

/// Any markup that can be attached to a message via `reply_markup`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(untagged)]
pub enum ReplyMarkup {
	Inline(InlineKeyboardMarkup),
	Reply(ReplyKeyboardMarkup),
	Remove(ReplyKeyboardRemove),
	ForceReply(ForceReply),
}

impl From<InlineKeyboardMarkup> for ReplyMarkup {
	fn from(markup: InlineKeyboardMarkup) -> Self {
		ReplyMarkup::Inline(markup)
	}
}

impl From<ReplyKeyboardMarkup> for ReplyMarkup {
	fn from(markup: ReplyKeyboardMarkup) -> Self {
		ReplyMarkup::Reply(markup)
	}
}

/// Result of methods that return either the edited message or `true`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(untagged)]
pub enum MessageOrBool {
	Message(Box<Message>),
	Bool(bool),
}

'''

def gen_types():
    out = [HAND_PREAMBLE]
    # First pass: structs (collect MULTI_ENUMS via field_rust_type)
    body = []
    for name in sorted(TYPES):
        t = TYPES[name]
        if name in ("InputFile", "MaybeInaccessibleMessage", "RichText"):
            continue
        if name in TAGGED_SUBTYPES:
            # Standalone struct too: some fields reference subtypes directly.
            union, tag_field, tag_value = TAGGED_SUBTYPES[name]
            body.append(gen_struct(name, t.get("fields") or [], constants={tag_field: tag_value}))
            variant = pascal(tag_value)
            moves = []
            for f in t.get("fields") or []:
                if f["name"] == tag_field:
                    continue
                moves.append(field_ident(f["name"]))
            moves_str = ", ".join(f"{m}: value.{m}" for m in moves)
            arg = "value" if moves else "_value"
            body.append(
                f"impl From<{name}> for {union} {{\n"
                f"\tfn from({arg}: {name}) -> Self {{\n"
                f"\t\t{union}::{variant} {{ {moves_str} }}\n"
                f"\t}}\n}}\n\n"
            )
            continue
        if t.get("subtypes"):
            kind, field, values = UNIONS[name]
            if kind == "tagged":
                body.append(gen_tagged_union(name, field, values))
            elif kind == "untagged":
                body.append(gen_untagged_union(name, t["subtypes"]))
            continue
        constants = {}
        for f in t.get("fields") or []:
            v = discriminator_constant(f)
            if v is not None and f["name"] in ("type", "status", "source"):
                constants[f["name"]] = v
        body.append(gen_struct(name, t.get("fields") or [], constants=constants))
    # Multi enums discovered during generation
    for enum_name, (kind, field, values) in sorted(MULTI_ENUMS.items()):
        if kind == "tagged":
            fake = {"description": "", "subtypes": list(values.keys())}
            saved = TYPES.get(enum_name)
            TYPES[enum_name] = fake
            body.append(gen_tagged_union(enum_name, field, values))
            if saved is None:
                del TYPES[enum_name]
        else:
            body.append(gen_untagged_union(enum_name, values))
    out.append("".join(body))
    out.append(MANUAL_TYPES)
    return "".join(out)

# --- method generation ------------------------------------------------------
def param_rust_type(method, field):
    if field["name"] == "parse_mode":
        return "ParseMode"
    return field_rust_type(method[0].upper() + method[1:], field)

def return_rust_type(method):
    returns = METHODS[method].get("returns") or []
    if set(returns) == {"Message", "Boolean"}:
        return "MessageOrBool"
    if len(returns) == 1:
        return base_type(returns[0])
    raise ValueError(f"unexpected returns for {method}: {returns}")

def arg_type(rust):
    if rust == "String":
        return "impl Into<String>"
    if rust == "ChatId":
        return "impl Into<ChatId>"
    return rust

def arg_expr(ident, rust):
    if rust in ("String", "ChatId"):
        return f"{ident}.into()"
    return ident

def gen_methods():
    out = []
    out.append('''//! Builder-style Bot API method calls.
//!
//! This module is generated from the official Bot API specification by
//! `tools/generate.py` — it covers every Bot API method. Every builder is
//! created from [`Bot`] (for example `bot.send_message(chat_id, text)`) and
//! executed with `.send().await`. Methods without parameters are direct
//! async calls on [`Bot`] (for example `bot.get_me().await`).
//!
//! Files referenced as `attach://name` inside media parameters can be
//! uploaded with the builder's `.attach("name", file)` method.

use crate::client::{send_params, Bot};
use crate::error::Result;
use crate::types::*;
use serde::Serialize;

''')
    bot_impl = ["impl Bot {\n"]
    for method in sorted(METHODS):
        spec_m = METHODS[method]
        fields = spec_m.get("fields") or []
        ret = return_rust_type(method)
        builder = method[0].upper() + method[1:]
        entry = snake(method)
        description = spec_m.get("description") or ""
        if not fields:
            bot_impl.append(doc(description, "\t"))
            bot_impl.append(f"\tpub async fn {entry}(&self) -> Result<{ret}> {{\n")
            bot_impl.append(f'\t\tself.call("{method}", &serde_json::json!({{}})).await\n')
            bot_impl.append("\t}\n\n")
            continue
        # params struct
        out.append(f"#[derive(Debug, Serialize)]\nstruct {builder}Params {{\n")
        for f in fields:
            rust = param_rust_type(method, f)
            ident = field_ident(f["name"])
            if f.get("required"):
                if ident != f["name"]:
                    out.append(f'\t#[serde(rename = "{f["name"]}")]' + "\n")
                out.append(f"\t{ident}: {rust},\n")
            else:
                rename = f', rename = "{f["name"]}"' if ident != f["name"] else ""
                out.append(f'\t#[serde(default, skip_serializing_if = "Option::is_none"{rename})]\n')
                out.append(f"\t{ident}: Option<{rust}>,\n")
        out.append("}\n\n")
        # builder
        required = [f for f in fields if f.get("required")]
        optional = [f for f in fields if not f.get("required")]
        chat_ctor = None
        if method.startswith("send"):
            for f in optional:
                if f["name"] == "chat_id":
                    chat_ctor = f
                    break
        file_fields = [f for f in fields if param_rust_type(method, f) == "InputFile"]
        out.append(doc(description, ""))
        out.append('#[must_use = "builders do nothing until .send().await is called"]\n')
        out.append(f"pub struct {builder}<'a> {{\n\tbot: &'a Bot,\n\tparams: {builder}Params,\n\tattachments: Vec<(String, InputFile)>,\n}}\n\n")
        out.append(f"impl<'a> {builder}<'a> {{\n")
        ctor_fields = ([chat_ctor] if chat_ctor else []) + required
        ctor_args = ", ".join(f"{field_ident(f['name'])}: {arg_type(param_rust_type(method, f))}" for f in ctor_fields)
        out.append(f"\tpub(crate) fn new(bot: &'a Bot{', ' + ctor_args if ctor_args else ''}) -> Self {{\n")
        inits = []
        for f in fields:
            ident = field_ident(f["name"])
            if f.get("required"):
                inits.append(f"{ident}: {arg_expr(ident, param_rust_type(method, f))}")
            elif chat_ctor is not None and f["name"] == "chat_id":
                inits.append(f"{ident}: Some({arg_expr(ident, param_rust_type(method, f))})")
            else:
                inits.append(f"{ident}: None")
        out.append(f"\t\tSelf {{ bot, params: {builder}Params {{ {', '.join(inits)} }}, attachments: Vec::new() }}\n")
        out.append("\t}\n\n")
        for f in optional:
            ident = field_ident(f["name"])
            rust = param_rust_type(method, f)
            out.append(doc(f.get("description") or "", "\t"))
            out.append(f"\tpub fn {ident}(mut self, {ident}: {arg_type(rust)}) -> Self {{\n")
            out.append(f"\t\tself.params.{ident} = Some({arg_expr(ident, rust)});\n")
            out.append("\t\tself\n\t}\n\n")
        out.append("\t/// Attaches a file for an `attach://name` reference inside media parameters.\n")
        out.append("\tpub fn attach(mut self, name: impl Into<String>, file: InputFile) -> Self {\n")
        out.append("\t\tself.attachments.push((name.into(), file));\n")
        out.append("\t\tself\n\t}\n\n")
        out.append(f"\tpub async fn send(self) -> Result<{ret}> {{\n")
        if file_fields:
            out.append("\t\tlet files: Vec<(String, InputFile)> = [\n")
            for f in file_fields:
                ident = field_ident(f["name"])
                if f.get("required"):
                    out.append(f'\t\t\tSome(("{f["name"]}".to_owned(), self.params.{ident}.clone())),\n')
                else:
                    out.append(f'\t\t\tself.params.{ident}.clone().map(|file| ("{f["name"]}".to_owned(), file)),\n')
            out.append("\t\t]\n\t\t.into_iter()\n\t\t.flatten()\n\t\t.collect();\n")
            out.append(f'\t\tsend_params(self.bot, "{method}", &self.params, files, self.attachments).await\n')
        else:
            out.append(f'\t\tsend_params(self.bot, "{method}", &self.params, Vec::new(), self.attachments).await\n')
        out.append("\t}\n}\n\n")
        # Bot entry point
        entry_args = ", ".join(f"{field_ident(f['name'])}: {arg_type(param_rust_type(method, f))}" for f in ctor_fields)
        call_args = ", ".join(field_ident(f["name"]) for f in ctor_fields)
        bot_impl.append(doc(description, "\t"))
        bot_impl.append(f"\tpub fn {entry}(&self{', ' + entry_args if entry_args else ''}) -> {builder}<'_> {{\n")
        bot_impl.append(f"\t\t{builder}::new(self{', ' + call_args if call_args else ''})\n")
        bot_impl.append("\t}\n\n")
    bot_impl.append("}\n")
    out.append("".join(bot_impl))
    return "".join(out)

methods_rs = gen_methods()
types_rs = gen_types()
(ROOT / "src/types.rs").write_text(types_rs)
(ROOT / "src/methods.rs").write_text(methods_rs)
print(f"types.rs: {len(types_rs)} bytes, methods.rs: {len(methods_rs)} bytes")
print("unions:", {k: v[0] for k, v in UNIONS.items()})
print("multi enums:", list(MULTI_ENUMS))
