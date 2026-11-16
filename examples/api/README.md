# api — a database-backed NXL JSON API served over HTTP

A minimal NXL-authored HTTP API: NXL handlers bound to routes in
`nxl.toml`, executed by the NUF server, backed by SQLite through the NDB
layer. Everything the handlers see — path parameters, query parameters,
headers, cookies and the request body — is an ordinary NXL value.

## Run it

```sh
cd examples/api
nexora serve
```

The server binds `127.0.0.1:8080` and creates `database/learners.sqlite`
on the first write. Until that happens, reads return an empty list and
writes create it.

## Endpoints

```sh
# Create two learners
curl -X POST http://127.0.0.1:8080/learners \
     -H 'Content-Type: application/json' -d '{"name":"ada"}'
curl -X POST http://127.0.0.1:8080/learners \
     -H 'Content-Type: application/json' -d '{"name":"grace"}'

# List them
curl http://127.0.0.1:8080/learners
# {"learners":[{"id":"1","name":"ada"},{"id":"2","name":"grace"}]}

# Get one by id (path parameter reaches the handler)
curl http://127.0.0.1:8080/learners/1
# {"id":"1","name":"ada"}
```

## How it is wired

```toml
[[route]]
method = "POST"
path = "/learners"
handler = "handlers/create.nxl"
```

routes name an NXL program. The program declares `handler(request)`:

```nxl
import std.collections;
import std.db;
import std.nuf;

fn handler(request) {
    let input = std.nuf.json_body(request);
    let name = collections.get(input, "name");
    let handle = std.db.open(".");
    std.db.script(handle, "CREATE TABLE IF NOT EXISTS learners (id INTEGER PRIMARY KEY, name TEXT NOT NULL);");
    std.db.execute(handle, "INSERT INTO learners (name) VALUES (?);", name);
    std.db.close(handle);
    return std.nuf.json_response(201, { "name": name });
}
```

The request arrives as an ordinary map — the `std::nuf` shape plus
`params` for route parameters (`/learners/42` → `request.params.id`) — and
the handler returns the response as an ordinary map: `status`, `body`,
`headers`. Headers the handler sets are attached to the response; the
framework's own middleware headers (`x-content-type-options`,
`referrer-policy`, `x-frame-options`) remain.

An exception inside the handler or a malformed response produces a bare
`500 Internal Server Error`; details are printed to the server's stderr
and never leaked to the client. A handler that does not compile still
lets the server bind, and the route answers with a bare 500 at request
time.
