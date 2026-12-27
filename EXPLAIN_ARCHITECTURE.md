# NEXORA Web Architecture: How `.nxl` Source Maps to Browser

## The Problem

When you run `nxl dev`, the development server serves static files from the `public/` directory. It does **not** execute your `.nxl` application code to generate HTTP responses. This is why the browser shows minimal content ("test_full_site Served by nexora dev...") instead of your full HTML page.

## The Architecture

NEXORA web development uses a **dual-track** system:

### Track 1: `.nxl` Source Code (Application Logic)
- Written in `.nxl` syntax
- Compiled to JavaScript by `nxl build`
- Contains business logic, validation, data models
- Example: `homepage()` function that returns HTML string, `registration_valid()`, etc.

### Track 2: `public/` Directory (HTTP Response)
- Served by `nxl dev` static file server
- Contains NXLHTML files (`*.nxlhtml`) and static assets
- `public/index.nxl` — the landing page that bootstraps the app
- `public/bootstrap.js` — console bridge for browser
- `public/styles.css` — styling

## How They Work Together

1. **`nxl init`** scaffolds project with basic `public/` structure
2. **`nxl build`** compiles `.nxl` → `build/debug/app.js` (runtime + your code)
3. **`nxl dev`** starts server serving `public/` at `http://127.0.0.1:3000`
4. **Browser loads `public/index.nxl`** which:
   - Imports `.nxl` modules (via compiled JS)
   - Prints boot log (what `print()` in `.nxl` outputs)
   - Shows splash screen
   - Clears when it sees "READY" line
   - Fills page content from the boot log

## What `public/index.nxl` Does

The default `public/index.nxl` (from `templates/web/public/index.nxl`) does:

```nxl
// Prints boot log from compiled .nxl program
from app.config import app_name;
from app.config import tagline;
from app.config import features;
from app.state import AppState;
from app.routes import routes;

// ... renders HTML with app name, tagline, features, routes
// The "READY" line clears the splash screen
print("READY");
```

And `public/main.nxl` (from `templates/web/src/main.nxl`) does:

```nxl
fn main() {
    print("booting " + app_name());
    print("tagline " + tagline());
    // ... advances state, prints routes, features
    print("READY");  // <--- This triggers splash screen clearing
}
```

## The Workflow for Full Website

To get your full HTML homepage + auth interface in the browser:

### Step 1: Write `.nxl` Source (Application Logic)
Your `src/main.nxl` defines:
- Data models, validation functions
- `homepage()` returns the full HTML string
- `main()` calls `print(homepage())`
- All your business logic

### Step 2: Build
```
nxl build
```
This compiles `.nxl` to `build/debug/app.js` which includes your `homepage()` function.

### Step 3: Copy Public Files
Copy the web template files into your project:
```bash
xcopy "C:\xampp\htdocs\nxl\templates\web\public" "C:\xampp\htdocs\myproject\public" /E /I /Y
xcopy "C:\xampp\htdocs\nxl\templates\web\src" "C:\xampp\htdocs\myproject\src" /E /I /Y
```

### Step 4: `nxl dev` and Browser
```
nxl dev
```
Browser at `http://127.0.0.1:3000` shows:
- Splash screen → boot log → "READY" → page content
- The boot log contains output from `print()` in your `.nxl` source
- Since `main()` prints `homepage()` HTML, the boot log includes your full HTML
- `public/index.nxl` reads the boot log and fills the page

### Step 5: What the Browser Actually Sees

The browser doesn't directly render your `.nxl` HTML string. Instead:

1. `public/index.nxl` is served
2. `public/bootstrap.js` captures what the program prints
3. The boot log (containing your `homepage()` HTML) is used to fill the landing page
4. When "READY" is seen, the splash clears and the page displays

**Alternative: Direct HTML Mode**
Remove the `layout = "main.nxlhtml"` line from `nxl.toml`, and the server serves bare `.nxlhtml` pages. But the default setup uses the boot-log mechanism.

## Key Insight

Your `.nxl` source code with `homepage()` returning the full HTML is **application logic**, not the HTTP response format. The `nxl dev` server serves the `public/` framework, and your `.nxl` output gets embedded via the boot log mechanism.

To verify your HTML is working, check the browser console - you should see your `homepage()` HTML printed as the boot log, and the page should fill in with that content after the splash clears.

## Minimal Fix

If you want to see your HTML immediately:

1. Keep your `.nxl` source as-is (with `homepage()` and `main()`)
2. Run `nxl build`
3. Run `nxl dev`
4. Open browser console (F12) - you should see:
   ```
   <!DOCTYPE html>
   <html lang="en">
   ...
   NEXORA WEBSITE SOURCE GENERATED
   ```
5. The page will display your HTML after the splash clears