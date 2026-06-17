import SwiftUI

struct SearchView: View {
    @State private var fromAirport = "MKE"
    @State private var toAirport = ""
    @State private var departureDate = Date()
    @State private var isExploreEverywhere = false
    @State private var passengers = 1
    @State private var isSearching = false
    @State private var navigateToResults = false
    
    var body: some View {
        NavigationStack {
            VStack {
                Form {
                    Section(header: Text("Flight Details")) {
                        TextField("From (City or Airport)", text: $fromAirport)
                        
                        if !isExploreEverywhere {
                            TextField("To (City or Airport)", text: $toAirport)
                        } else {
                            Text("🌴 Exploring Everywhere (Cheapest Countries)")
                                .foregroundColor(.green)
                        }
                        
                        Toggle("Explore Everywhere", isOn: $isExploreEverywhere)
                    }
                    
                    Section(header: Text("Travel Date")) {
                        DatePicker("Departure", selection: $departureDate, displayedComponents: .date)
                    }
                    
                    Section(header: Text("Passengers")) {
                        Stepper("\(passengers) Passenger\(passengers > 1 ? "s" : "")", value: $passengers, in: 1...9)
                    }
                    
                    Section {
                        Button(action: startSearch) {
                            if isSearching {
                                ProgressView()
                                    .frame(maxWidth: .infinity)
                            } else {
                                Text("Search Flights")
                                    .frame(maxWidth: .infinity)
                                    .bold()
                            }
                        }
                        .foregroundColor(.white)
                        .listRowBackground(Color.blue)
                    }
                }
            }
            .navigationTitle("Soar Flights")
            .navigationDestination(isPresented: $navigateToResults) {
                SearchResultsView()
            }
        }
    }
    
    private func startSearch() {
        isSearching = true
        // Simulate API search call
        DispatchQueue.main.asyncAfter(deadline: .now() + 1.5) {
            isSearching = false
            navigateToResults = true
        }
    }
}

#Preview {
    SearchView()
}
