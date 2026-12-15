# Web applications

A NXL web application is a set of routes and a set of pages. `nexora serve`
builds a real HTTP server from them; `nexora dev` is the development server for
the browser program.

## Declaring routes

Routes live in `nxl.toml`. Nothing is inferred — what you write is what is
served.

```toml
[web]
host = "127.0.0.1"
port = 8080
# Wrapped around every page. Remove to serve bare pages.
layout = "main.nxlhtml"
# Served, with a real 404 status, for any path that matches no route.
not_found = "404.nxlhtml"

[[route]]
method = "GET"
path = "/"
page = "home.nxlhtml"

[[route]]
# `:id` becomes a variable named `id` in the page.
method = "GET"
path = "/posts/:id"
page = "post.nxlhtml"

[[route]]
method = "GET"
path = "/contact"
page = "contact.nxlhtml"

[[route]]
# Fields listed here must be present and non-empty. A submission missing one
# comes back as 422 with the page redrawn and `error` bound.
method = "POST"
path = "/contact"
page = "contact.nxlhtml"
validate = ["name", "email", "message"]
```

`page`, `layout` and `not_found` are file names inside `pages/` and `layouts/`.
An unknown key in a `[[route]]`, a path that does not start with `/`, a method
other than `GET` or `POST`, and a route with no `page` are all reported with a
line number rather than ignored. Only `GET` and `POST` routes are supported;
other HTTP methods are not declared by the manifest. Handler routes execute
through the VM with a 30-second request deadline and return a generic `504`
when that deadline is exceeded.

## Pages

Pages are `.nxlhtml` templates. Two forms, both of which leave the document
valid markup:

- `<nxl> … </nxl>` — statements, run where they appear. What they print joins
  the page.
- `<nxl expr="…" />` — one value, **escaped on output, always**.
- `<nxl raw="…" />` — one value, inserted as markup. This is how a layout
  inserts a page it already rendered; it is the deliberate way to opt out of
  escaping, so it is spelled differently.

## Values a page can use

Path parameters, query fields and submitted form fields are bound as variables
before the page runs, so `id` is just `id`:

```html
<h1>Post <nxl expr="id" /></h1>
```

NXL has no way to ask whether a name exists, so these are always bound, to an
empty string when the request did not supply them:

| Name | Meaning |
| --- | --- |
| `method` | `"GET"` or `"POST"` |
| `path` | The request path |
| `error` | The validation message, or `""` |
| `has_error` | `"true"` or `"false"` |
| `q` | Conventional search-term query parameter |
| `page` | Conventional page-number query parameter |

A field listed in `validate` is also always bound on a POST, so a page that
draws a form still compiles on the submission that is missing something.

`app_name` is bound to the project's `name` from `nxl.toml`, for pages and for
the layout, so a layout's `<title>` and brand can be written as
`<nxl expr="app_name" />` instead of hard-coding a string. It is bound for the
404 page too, which renders through the same path.

A submission that passes validation renders the same page with `method` set to
`POST` and `has_error` `"false"`, which is how the starter shows its success
state:

```html
<nxl>
if method == "POST" && has_error == "false" {
    print("<p class=\"success\" role=\"status\">Thank you.</p>");
}
</nxl>
```

## Forms

```html
<form method="post" action="/contact">
  <input name="name" value="<nxl expr='name' />">
  <button type="submit">Send</button>
</form>
```

The page is redrawn with what was submitted, and `error` carries the message.
Nothing is stored: there is no session handling and no database behind this.

## Handler routes

A route may point at an NXL program as a handler instead of a template.
The handler is an ordinary program that declares a `handler(request)`
function; it is compiled once per process and executed once per request.

```toml
[[route]]
method = "GET"
path = "/api/learners"
handler = "handlers/list.nxl"
```

```nxl
import std.collections;
import std.db;
import std.nuf;

fn handler(request) {
    let handle = std.db.open(".");
    let rows = std.db.query(handle, "SELECT name, score FROM learners;");
    std.db.close(handle);
    return std.nuf.json_response(200, { "learners": rows });
}
```

The handler receives the request as an ordinary map — the same shape
`std::nuf::request` builds:

`{ method, path, query: {name: value}, headers: {name: value}, cookies: {name: value}, body: String }`

`method` and `path` are strings. `query`, `headers` and `cookies` are maps
(header names are lower-cased; cookies and query values are
percent-decoded). `body` is the raw request body as a string — parse it
yourself, e.g. with `std.nuf.json_body(request)` for JSON bodies or split
on `&` for form-encoded bodies.

The handler returns the response as an ordinary map. Three keys are
recognized — `status` (an `Int` in `100..=599`, default `200`), `body` (a
`String`, default `""`) and `headers` (a map of `String` to `String`) —
and any other key is an error. Build the response map with
`std.nuf.json_response`, `std.nuf.response`, `std.nuf.redirect`,
`std.nuf.error_response` and `std.nuf.with_header`.

An exception inside a handler and a malformed response both produce a
bare `500 Internal Server Error` with details printed to stderr — the
handler's error text is never handed to the client. Handler routes take no
`validate`: an NXL handler validates its own input, by reading the body
and returning the status code and error body of its choosing. Path
parameters (`:name`), query parameters, headers, cookies and the body are
all available to the handler; `/openapi.json` lists handler routes with a
`NXL handler <file>` description.

A missing handler file, a handler that fails to compile, or a handler
without a `handler(request)` function produce the same bare 500 at
request time — `nxl serve` starts fine and reports the cause in the
server's stderr on the first request.

## What this is not

A page route is still a template: it cannot choose a status code or set a
header by itself. Handler routes are the counterpart: they receive the
request as data, run NXL code, and return the response as data.

Every response — a page, a handler's answer, the 404, `/openapi.json` —
leaves through the same middleware and carries `x-content-type-options: nosniff`,
`referrer-policy: strict-origin-when-cross-origin` and `x-frame-options: DENY`.
A handler can add headers of its own with `std.nuf.with_header`; the
middleware's headers are not removable from NXL, by design.

Pages render by printing: every printed piece becomes its own line, exactly as
a plain `.nxl` program does. The newlines are harmless in HTML but mean byte
comparisons against a page need to account for them.

NXL arrays support `std.collections.append`/`concat`, so a page that
collects results appends them as it goes.