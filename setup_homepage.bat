@echo off
:: NEXORA Full Homepage Setup Script
:: This script sets up a project with the modified framework that serves
:: full homepages + authentication beyond the preloading stage.

setlocal enabledelayedexpansion

:: Step 1: Kill any running nxl processes
echo Killing any running nxl processes...
taskkill /F /IM nxl.exe 2>nul
timeout /t 1 >nul

:: Step 2: Create fresh project directory
echo.
echo ==========================================
echo Creating NEXORA project for full homepage
echo ==========================================
set /P PROJECT_NAME="Enter project name (no spaces): "
if "%PROJECT_NAME%"=="" set PROJECT_NAME=mywebsite
set PROJECT_DIR=C:\xampp\htdocs\%PROJECT_NAME%

if exist "%PROJECT_DIR%" (
    echo Removing existing project directory...
    rmdir /s /q "%PROJECT_DIR%" 2>nul
)

mkdir "%PROJECT_DIR%"
cd "%PROJECT_DIR%"

:: Step 3: Initialize NXL project
echo.
echo Initializing NXL project...
C:\xampp\htdocs\nxl\dist\windows-x64\nxlc.exe init

:: Step 4: Copy MODIFIED framework files INTO the project
echo.
echo ==========================================
echo Copying modified framework files...
echo ==========================================
echo This is the critical step that enables full homepage serving...

copy C:\xampp\htdocs\nxl\templates\web\public\index.nxl public\index.nxl
copy C:\xampp\htdocs\nxl\templates\web\public\bootstrap.js public\bootstrap.js

:: Verify copies
echo.
echo Verifying files...
if exist public\index.nxl (
    echo [OK] public\index.nxl copied
) else (
    echo [FAIL] public\index.nxl not found
)

if exist public\bootstrap.js (
    echo [OK] public\bootstrap.js copied
) else (
    echo [FAIL] public\bootstrap.js not found
)

:: Step 5: Write the .nxl source with full homepage
echo.
echo ==========================================
echo Writing .nxl source code...
echo ==========================================

type nul > src\main.nxl
cat >> src\main.nxl << 'HEREDOC'
// ================================================
// NEXORA NXL - FULL WEBSITE HOMEPAGE + AUTHENTICATION
// ================================================

const SITE_NAME: String = "NEXORA"
const SITE_VERSION: String = "1.0.0"

// ================================================
// 1. WEBSITE DATA MODEL
// ================================================

struct Account {
    fullname: String
    email: String
    password_digest: String
}

// ================================================
// 2. REGISTRATION VALIDATION
// ================================================

fn registration_valid(
    fullname: String,
    email: String,
    password: String,
    confirmation: String
) -> Bool {

    if fullname == "" {
        return false
    }

    if email == "" {
        return false
    }

    if password == "" {
        return false
    }

    if password != confirmation {
        return false
    }

    return true
}

// ================================================
// 3. LOGIN VALIDATION
// ================================================

fn login_valid(
    email: String,
    password: String
) -> Bool {

    if email == "" {
        return false
    }

    if password == "" {
        return false
    }

    return true
}

// ================================================
// 4. WEBSITE HOMEPAGE
// ================================================

fn homepage() -> String {

    return `
<!DOCTYPE html>
<html lang="en">

<head>
    <meta charset="UTF-8">
    <meta name="viewport"
          content="width=device-width, initial-scale=1.0">

    <title>NEXORA | Build Beyond Limits</title>

    <style>

        * {
            margin: 0;
            padding: 0;
            box-sizing: border-box;
        }

        body {
            font-family: Arial, sans-serif;
            background: #080d19;
            color: #ffffff;
        }

        header {
            display: flex;
            justify-content: space-between;
            align-items: customer;
            padding: 22px 8%;
            background: #101a2d;
            border-bottom: 1px solid #25334c;
        }

        .logo {
            color: #718cff;
            font-size: 28px;
            font-weight: bold;
            letter-spacing: 3px;
        }

        nav a {
            color: white;
            text-decoration: none;
            margin: 12px;
        }

        .button {
            display: inline-block;
            padding: 13px 23px;
            background: #647cff;
            color: white;
            text-decoration: none;
            border-radius: 8px;
        }

        .hero {
            padding: 110px 8%;
            text-align: center;
            background: linear-gradient(
                135deg, #101a36, #182b50, #080d19
            );
        }

        .hero h1 {
            font-size: 55px;
            margin-bottom: 22px;
        }

        .hero p {
            max-width: 650px;
            margin: auto;
            color: #bdc8dc;
            line-height: 1.8;
        }

        section {
            padding: 75px 8%;
        }

        .section-title {
            text-align: center;
            margin-bottom: 35px;
            font-size: 32px;
        }

        .features {
            display: grid;
            grid-template-columns:
                repeat(auto-fit, minmax(220px, 1fr));
            gap: 25px;
        }

        .card {
            background: #121d32;
            border: 1px solid #293b5b;
            border-radius: 14px;
            padding: 28px;
        }

        .card h3 {
            color: #8298ff;
            margin-bottom: 15px;
        }

        .card p {
            color: #bdc8dc;
            line-height: 1.7;
        }

        .auth-area {
            display: grid;
            grid-template-columns:
                repeat(auto-fit, minmax(280px, 1fr));
            gap: 25px;
        }

        input {
            width: 100%;
            padding: 14px;
            margin: 10px 0;
            border-radius: 7px;
            border: 1px solid #344563;
            background: #080d19;
            color: white;
        }

        button {
            width: 100%;
            padding: 14px;
            margin-top: 12px;
            border: none;
            border-radius: 7px;
            background: #647cff;
            color: white;
            cursor: pointer;
        }

        footer {
            text-align: center;
            padding: 35px;
            background: #101a2d;
            color: #9eabc2;
        }

        @media(max-width: 700px) {
            header {
                flex-wrap: wrap;
                gap: 15px;
            }

            nav {
                width: 100%;
            }

            .hero h1 {
                font-size: 37px;
            }
        }

    </style>
</head>

<body>

    <!-- NAVIGATION -->

    <header>

        <div class="logo">NEXORA</div>

        <nav>
            <a href="#home">Home</a>
            <a href="#about">About</a>
            <a href="#services">Services</a>
            <a href="#login">Login</a>
            <a href="#register">Register</a>
        </nav>

    </header>

    <!-- HOMEPAGE HERO -->

    <section class="hero" id="home">

        <h1>Build Beyond Limits.</h1>

        <p>
            Welcome to NEXORA, a new generation
            technology ecosystem designed to empower
            developers, businesses and innovators.

            Create, connect, develop and transform
            your digital ideas into reality.
        </p>

        <br><br>

        <a class="button" href="#register">
            Get Started
        </a>

        <a class="button" href="#services">
            Explore Services
        </a>

    </section>

    <!-- ABOUT -->

    <section id="about">

        <h2 class="section-title">
            About NEXORA
        </h2>

        <div class="card">

            <h3>One Language. Multiple Possibilities.</h3>

            <p>
                NEXORA is a modern programming language
                and technology ecosystem focused on
                simplifying software development.

                Its vision includes web, mobile, desktop,
                cloud, automation and intelligent systems.
            </p>

        </div>

    </section>

    <!-- SERVICES -->

    <section id="services">

        <h2 class="section-title">
            Our Technology Ecosystem
        </h2>

        <div class="features">

            <div class="card">
                <h3>Web Development</h3>
                <p>
                    Build modern and responsive
                    websites and web applications.
                </p>
            </div>

            <div class="card">
                <h3>Mobile Development</h3>
                <p>
                    Develop applications for
                    modern mobile platforms.
                </p>
            </div>

            <div class="card">
                <h3>Desktop Development</h3>
                <p>
                    Create powerful desktop software
                    and productivity applications.
                </p>
            </div>

            <div class="card">
                <h3>Cloud Technology</h3>
                <p>
                    Connect applications and
                    distributed computing systems.
                </p>
            </div>

        </div>

    </section>

    <!-- INLINE AUTHENTICATION INTERFACE -->

    <section id="authentication">

        <h2 class="section-title">
            Access Your NEXORA Account
        </h2>

        <div class="auth-area">

            <!-- LOGIN -->

            <div class="card" id="login">

                <h3>Welcome Back</h3>

                <p>Sign in to your account.</p>

                <form method="POST"
                      action="/auth/login">

                    <input
                        type="email"
                        name="email"
                        placeholder="Email Address"
                        required
                    >

                    <input
                        type="password"
                        name="password"
                        placeholder="Password"
                        required
                    >

                    <button type="submit">
                        Sign In
                    </button>

                </form>

                <p>
                    <a href="/auth/forgot-password">
                        Forgot Password?
                    </a>
                </p>

            </div>

            <!-- REGISTRATION -->

            <div class="card" id="register">

                <h3>Create Your Account</h3>

                <p>Join the NEXORA ecosystem.</p>

                <form method="POST"
                      action="/auth/register">

                    <input
                        type="text"
                        name="fullname"
                        placeholder="Full Name"
                        required
                    >

                    <input
                        type="email"
                        name="email"
                        placeholder="Email Address"
                        required
                    >

                    <input
                        type="password"
                        name="password"
                        placeholder="Create Password"
                        required
                    >

                    <input
                        type="password"
                        name="confirmation"
                        placeholder="Confirm Password"
                        required
                    >

                    <button type="submit">
                        Create Account
                    </button>

                </form>

            </div>

        </div>

    </section>

    <!-- FOOTER -->

    <footer>

        <h3>NEXORA</h3>

        <p>
            Build Beyond Limits.
        </p>

        <p>
            © 2026 NEXORA Ecosystem.
            All Rights Reserved.
        </p>

    </footer>

</body>
</html>
`
HEREDOC

:: Step 6: Build and run
echo.
echo ==========================================
echo Building and running...
echo ==========================================

C:\xampp\htdocs\nxl\dist\windows-x64\nxlc.exe build

echo.
echo Starting development server...
timeout /t 2 >nul
C:\xampp\htdocs\nxl\dist\windows-x64\nxlc.exe dev

:: Step 7: Open browser
echo.
echo Opening browser in 3 seconds...
timeout /t 3 >nul
start http://127.0.0.1:3000

echo.
echo ==========================================
echo SUCCESS! Setup complete.
echo ==========================================
echo .
echo 1. Open http://127.0.0.1:3000 in your browser
echo 2. You should see the FULL homepage with:
echo   - Navigation bar (Home, About, Services, Login, Register)
echo   - Hero section
echo   - About section
echo   - Services section
echo   - **Authentication interface** (Login + Registration forms)
echo   - Footer
echo .
echo "The bootstrap.js detection of <!DOCTYPE html> will skip the splash screen"
echo "and render the homepage immediately."
echo .
endlocal