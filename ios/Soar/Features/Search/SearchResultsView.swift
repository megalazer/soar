import SwiftUI

struct FlightResult: Identifiable {
    let id: String
    let airline: String
    let flightNumber: String
    let origin: String
    let destination: String
    let time: String
    let price: String
    let milesCost: String?
    let bookingPath: String // "airline_direct" | "gds"
}

struct SearchResultsView: View {
    @State private var flights = [
        FlightResult(id: "1", airline: "UA", flightNumber: "UA101", origin: "JFK", destination: "LAX", time: "8:00 AM - 11:30 AM", price: "$250", milesCost: "15,000 miles", bookingPath: "airline_direct"),
        FlightResult(id: "2", airline: "AA", flightNumber: "AA202", origin: "JFK", destination: "LAX", time: "10:15 AM - 1:45 PM", price: "$310", milesCost: nil, bookingPath: "airline_direct"),
        FlightResult(id: "3", airline: "B6", flightNumber: "B6303", origin: "JFK", destination: "LAX", time: "2:00 PM - 5:30 PM", price: "$220", milesCost: nil, bookingPath: "gds")
    ]
    
    @State private var selectedFlight: FlightResult? = nil
    @State private var isBooking = false
    @State private var showConfirmation = false
    
    var body: some View {
        List(flights) { flight in
            VStack(alignment: .leading, spacing: 8) {
                HStack {
                    Text(flight.airline)
                        .bold()
                        .font(.title3)
                    Text(flight.flightNumber)
                        .foregroundColor(.gray)
                    
                    Spacer()
                    
                    Text(flight.price)
                        .bold()
                        .font(.title3)
                        .foregroundColor(.blue)
                }
                
                HStack {
                    Text("\(flight.origin) ➔ \(flight.destination)")
                    Spacer()
                    Text(flight.time)
                }
                .font(.subheadline)
                
                HStack {
                    if flight.bookingPath == "airline_direct" {
                        Text("👤 United direct")
                            .font(.caption)
                            .padding(4)
                            .background(Color.green.opacity(0.2))
                            .foregroundColor(.green)
                            .clipShape(RoundedRectangle(cornerRadius: 4))
                    } else {
                        Text("🌐 GDS booking")
                            .font(.caption)
                            .padding(4)
                            .background(Color.orange.opacity(0.2))
                            .foregroundColor(.orange)
                            .clipShape(RoundedRectangle(cornerRadius: 4))
                    }
                    
                    if let miles = flight.milesCost {
                        Text("💎 \(miles)")
                            .font(.caption)
                            .padding(4)
                            .background(Color.purple.opacity(0.2))
                            .foregroundColor(.purple)
                            .clipShape(RoundedRectangle(cornerRadius: 4))
                    }
                }
            }
            .padding(.vertical, 4)
            .contentShape(Rectangle())
            .onTapGesture {
                selectedFlight = flight
            }
        }
        .navigationTitle("Flight Results")
        .sheet(item: $selectedFlight) { flight in
            BookingConfirmationSheet(flight: flight, isBooking: $isBooking, showConfirmation: $showConfirmation)
        }
    }
}

struct BookingConfirmationSheet: View {
    let flight: FlightResult
    @Binding var isBooking: Bool
    @Binding var showConfirmation: Bool
    @Environment(\.dismiss) var dismiss
    
    var body: some View {
        VStack(spacing: 24) {
            Text("Confirm Flight Booking")
                .font(.headline)
                .padding(.top)
            
            VStack(alignment: .leading, spacing: 12) {
                HStack {
                    Text("Flight:")
                    Spacer()
                    Text("\(flight.airline) \(flight.flightNumber)").bold()
                }
                HStack {
                    Text("Route:")
                    Spacer()
                    Text("\(flight.origin) to \(flight.destination)").bold()
                }
                HStack {
                    Text("Time:")
                    Spacer()
                    Text(flight.time).bold()
                }
                HStack {
                    Text("Total Price:")
                    Spacer()
                    Text(flight.price).bold().foregroundColor(.blue)
                }
                if let miles = flight.milesCost {
                    HStack {
                        Text("Miles Option:")
                        Spacer()
                        Text(miles).bold().foregroundColor(.purple)
                    }
                }
            }
            .padding()
            .background(Color(.secondarySystemBackground))
            .cornerRadius(12)
            
            if flight.bookingPath == "airline_direct" {
                Text("🤖 AI agent will log in to your airline account and secure this booking first-party.")
                    .font(.caption)
                    .foregroundColor(.gray)
                    .multilineTextAlignment(.center)
                    .padding(.horizontal)
            }
            
            Button(action: startBooking) {
                if isBooking {
                    ProgressView()
                        .frame(maxWidth: .infinity)
                } else {
                    Text("Book Instantly")
                        .frame(maxWidth: .infinity)
                        .bold()
                }
            }
            .buttonStyle(.borderedProminent)
            .controlSize(.large)
            .tint(.blue)
            
            Button("Cancel", role: .cancel) {
                dismiss()
            }
        }
        .padding()
        .presentationDetents([.medium])
    }
    
    private func startBooking() {
        isBooking = true
        // Simulate gRPC/Temporal booking flow
        DispatchQueue.main.asyncAfter(deadline: .now() + 3) {
            isBooking = false
            dismiss()
        }
    }
}
