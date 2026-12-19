# SurveyCalc

A Rust-powered surveying and geomatics calculator.

<!-- TODO: Add project logo -->
<!-- ![SurveyCalc Logo](./assets/logo.png) -->

<!-- TODO: Add application URL -->
<!-- [Launch SurveyCalc](https://surveycalc.example.com) -->

## Overview

SurveyCalc is an open-source calculator designed for land surveyors,
geomatics professionals, engineers, students, and educators.

The project aims to provide accurate, transparent, and well-documented
surveying calculations through a modern web interface backed by a
reusable Rust calculation engine.

Calculations will be developed using established mathematical methods,
authoritative references, and independently verifiable test cases.

## Planned Calculators

- Angle and unit conversions
- Coordinate geometry (COGO)
- Coordinate inverse and direct calculations
- Intersections and resections
- Traverse calculations and adjustments
- Horizontal and vertical curves
- Geodetic calculations
- Coordinate transformations
- Area and volume calculations
- Construction and leveling calculations
- Surveying statistics

## Technology Stack

| Technology   | Purpose                               |
| ------------ | ------------------------------------- |
| Rust         | Calculation engine                    |
| Axum         | Backend API                           |
| Tokio        | Asynchronous runtime                  |
| Serde        | Serialization                         |
| WebAssembly  | Browser-based calculation execution   |
| wasm-bindgen | Rust and JavaScript interoperability  |
| wasm-pack    | WebAssembly build tooling             |
| SvelteKit    | Web application                       |
| TypeScript   | Frontend development                  |
| Vite+        | Frontend development tooling          |
| Cargo        | Rust package and workspace management |
| pnpm         | Frontend package management           |
| mise         | Development environment management    |

## Architecture

SurveyCalc separates mathematical calculations from the application
interfaces that consume them.

The core Rust library provides calculation logic that can be accessed
through WebAssembly in the browser or natively through the Axum API.

```text
              SvelteKit Frontend
                /           \
       WebAssembly         Axum API
                \           /
             Rust Calculation
                   Engine
```

### Project Structure

```text
survey-calc-rs/
├── apps/
│   └── calculator/       # SvelteKit web application
├── crates/
│   ├── survey-core/      # Surveying calculation engine
│   ├── survey-wasm/      # WebAssembly bindings
│   └── survey-api/       # Axum API
├── Cargo.toml            # Cargo workspace configuration
├── Cargo.lock            # Rust dependency lockfile
├── mise.toml             # Development tools
├── LICENSE
└── README.md
```

## Getting Started

### Prerequisites

- Git
- mise
- Vite+

Project-specific development tools are managed through `mise.toml`.

### Installation

Clone the repository:

```sh
git clone git@github.com:TechSolvd/survey-calc-rs.git
cd survey-calc-rs
```

Install the development tools:

```sh
mise install
```

Install frontend dependencies:

```sh
cd apps/calculator
vp install
```

## Development

### Rust

From the repository root:

```sh
cargo check --workspace
cargo test --workspace
cargo fmt --all
cargo clippy --workspace
```

### Frontend

From `apps/calculator/`:

```sh
vp dev
```

Run formatting, linting, and type checks:

```sh
vp check
vpr check
```

## Calculation Standards

Surveying calculations should:

- Follow established mathematical and surveying principles.
- Reference authoritative publications where applicable.
- Identify assumptions, units, and calculation limitations.
- Maintain consistent numerical precision.
- Validate inputs and handle invalid conditions appropriately.
- Include independently verifiable test cases.
- Separate calculation logic from presentation and API logic.

## Project Status

SurveyCalc is currently in early development. The initial project
structure and development environment have been established.

The surveying calculation engine and user interfaces are under
development and are not yet ready for professional use.

<!-- TODO: Add screenshots once the application is functional -->
<!-- ![SurveyCalc Screenshot](./assets/screenshots/calculator.png) -->

## Contributing

Contributions, bug reports, feature suggestions, and improvements
to calculation methods and documentation are welcome.

<!-- TODO: Add contributing guidelines -->
<!-- See [CONTRIBUTING.md](./CONTRIBUTING.md) for details. -->

## License

SurveyCalc is licensed under the Apache License, Version 2.0.

See the LICENSE file for details.

## Disclaimer

SurveyCalc is provided without warranty. Users are responsible for
independently verifying calculation results and determining their
suitability for professional applications.

SurveyCalc does not replace professional judgment, applicable surveying
standards, or project-specific quality control procedures.

## Maintainer

TechSolvd

<!-- TODO: Add maintainer contact information -->
<!-- [TechSolvd](https://example.com) -->
