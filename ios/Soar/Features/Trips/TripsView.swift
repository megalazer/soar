import SwiftUI

struct Trip: Identifiable {
    let id: String
    let origin: String
    let destination: String
    let date: String
    let airline: String
    let pnr: String
    let status: String
}

struct TripsView: View {
    @State private var trips = [
        Trip(id: "1", origin: "JFK", destination: "LAX", date: "Jun 20, 2026", airline: "United Airlines", pnr: "UAXYZ123", status: "Confirmed")
    ]
    
    var body: some View {
        NavigationStack {
            List(trips) { trip in
                VStack(alignment: .leading, spacing: 12) {
                    HStack {
                        Text("\(trip.origin) ➔ \(trip.destination)")
                            .font(.headline)
                        Spacer()
                        Text(trip.status)
                            .font(.subheadline)
                            .bold()
                            .foregroundColor(.green)
                    }
                    
                    HStack {
                        Text(trip.date)
                        Spacer()
                        Text(trip.airline)
                    }
                    .font(.subheadline)
                    .foregroundColor(.gray)
                    
                    HStack {
                        Text("Record Locator (PNR):")
                            .font(.caption)
                        Text(trip.pnr)
                            .font(.caption)
                            .bold()
                        
                        Spacer()
                        
                        Button(action: showBoardingPass) {
                            Text("Boarding Pass")
                                .font(.caption)
                                .bold()
                                .foregroundColor(.white)
                                .padding(.horizontal, 8)
                                .padding(.vertical, 4)
                                .background(Color.blue)
                                .cornerRadius(4)
                        }
                    }
                    .padding(.top, 4)
                }
                .padding(.vertical, 4)
            }
            .navigationTitle("Your Trips")
        }
    }
    
    private func showBoardingPass() {
        // Show boarding pass QR and "Add to Apple Wallet" trigger
    }
}

#Preview {
    TripsView()
}
