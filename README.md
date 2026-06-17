# Soar - Native iOS Flight Booking App (AI Agent Backed)

Soar is a flight booking application designed to make booking a flight as simple and seamless as booking an Uber. 

Users connect their own airline accounts (e.g., American Airlines, United, Delta, Southwest) directly. When they search and book a flight, an autonomous AI browser agent logs in as the user, applies their frequent flyer status, uses/accrues miles, checks them in, and manages price-drop refunds first-party.

## Repository Structure

```
soar/
├── ios/                              # SwiftUI Xcode Workspace
│   ├── Soar/                         # Primary iOS codebase
│   │   ├── App/                      # Application entry point
│   │   ├── Features/                 # Feature modules (Search, Trips, Profile, Paywall, Onboarding)
│   │   ├── Core/                     # Shared components (Networking, Store, Auth, Wallet)
│   │   └── Resources/                # Asset catalogs, localization
│   ├── SoarTests/                    # Unit Tests
│   └── fastlane/                     # iOS automation & deployment
│
├── backend/
│   ├── gateway/                      # Rust (Axum) API Gateway (gated with JWT & Twilio OTP)
│   ├── agents/                       # Python (Temporal) AI Agent Workers (Playwright + LLMs)
│   └── proto/                        # Protobuf schemas for gateway-agent communication
│
├── infra/                            # Infrastructure-as-code & Deployment configurations
│   ├── terraform/                    # AWS cloud provisioning
│   ├── kubernetes/                   # EKS deployment manifests
│   └── docker/                       # Local Docker Compose environment
│
└── docs/                             # Architecture Decision Records (ADRs) & OpenAPI specs
```

## Getting Started

### Prerequisites

Ensure you have the following installed:
- Xcode 15+ (for iOS)
- Rust 1.75+ (for gateway)
- Python 3.11+ (for agents)
- Docker & Docker Compose
- Temporal CLI

### Local Development

1. **Spin up local data stores and Temporal:**
   ```bash
   make dev-up
   ```

2. **Run the API Gateway (Rust):**
   ```bash
   cd backend/gateway
   cargo run
   ```

3. **Run the Agent Workers (Python):**
   ```bash
   cd backend/agents
   poetry install
   poetry run python -m src.main
   ```

4. **Run the iOS App:**
   Open `ios/Soar.xcodeproj` in Xcode and run on an iOS Simulator (iOS 17+ target).

## Core Architecture Design Decisions

1. **User-Credentialed First-Party Booking:** Unlike traditional aggregators that wrap GDS APIs (like Duffel) as a third-party, Soar's AI browser agents perform bookings *directly* on airline websites using the user's encrypted credentials. GDS is used strictly as a fallback.
2. **Durable Workflows with Temporal:** Flight booking involves long-running, multi-step browser automation flows (navigating forms, handling 2FA, charging Stripe, verifying tickets). We use Temporal to ensure all actions are durable, traceable, and support automated rollbacks (Saga pattern).
3. **Rust Gateway + Python Workers:** High-throughput, low-latency API gateway written in Rust (Axum) handles client connections. Python is used for agents due to its rich ecosystem of AI/LLM tooling (LangChain, instructor) and browser automation (Playwright).
4. **Subscription & Paywall Gating via RevenueCat:** All premium features (such as automated booking, check-ins, and price monitoring) are managed and validated via RevenueCat entitlements.

## License

Proprietary. All rights reserved.
