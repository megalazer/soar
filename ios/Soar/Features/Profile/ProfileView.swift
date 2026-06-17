import SwiftUI

struct ConnectedAccount: Identifiable {
    let id: String
    let name: String
    let ffNumber: String
    let miles: String
    let tier: String
    let status: String // "active" | "2fa_needed" | "expired"
}

struct ProfileView: View {
    @State private var firstName = "John"
    @State private var lastName = "Doe"
    @State private var dateOfBirth = "1990-01-01"
    @State private var ktn = "123456789"
    @State private var showConnectSheet = false
    
    @State private var accounts = [
        ConnectedAccount(id: "1", name: "United Airlines", ffNumber: "UA12345678", miles: "45,000 miles", tier: "Premier Gold", status: "active"),
        ConnectedAccount(id: "2", name: "American Airlines", ffNumber: "AA87654321", miles: "85,200 miles", tier: "Platinum Pro", status: "2fa_needed")
    ]
    
    var body: some View {
        NavigationStack {
            Form {
                Section(header: Text("Traveler Profile")) {
                    TextField("First Name", text: $firstName)
                    TextField("Last Name", text: $lastName)
                    TextField("Date of Birth", text: $dateOfBirth)
                    TextField("TSA PreCheck KTN", text: $ktn)
                }
                
                Section(header: Text("Connected Airline Accounts")) {
                    ForEach(accounts) { account in
                        HStack {
                            VStack(alignment: .leading, spacing: 4) {
                                Text(account.name)
                                    .bold()
                                Text("\(account.tier) • \(account.ffNumber)")
                                    .font(.caption)
                                    .foregroundColor(.gray)
                            }
                            
                            Spacer()
                            
                            VStack(alignment: .trailing, spacing: 4) {
                                Text(account.miles)
                                    .font(.subheadline)
                                    .foregroundColor(.blue)
                                
                                if account.status == "2fa_needed" {
                                    Text("2FA Required")
                                        .font(.caption2)
                                        .bold()
                                        .padding(.horizontal, 6)
                                        .padding(.vertical, 2)
                                        .background(Color.yellow.opacity(0.2))
                                        .foregroundColor(.orange)
                                        .cornerRadius(4)
                                } else {
                                    Text("Connected")
                                        .font(.caption2)
                                        .padding(.horizontal, 6)
                                        .padding(.vertical, 2)
                                        .background(Color.green.opacity(0.2))
                                        .foregroundColor(.green)
                                        .cornerRadius(4)
                                }
                            }
                        }
                    }
                    
                    Button("Connect Airline Account") {
                        showConnectSheet = true
                    }
                }
            }
            .navigationTitle("Profile Settings")
            .sheet(isPresented: $showConnectSheet) {
                ConnectAccountSheet()
            }
        }
    }
}

struct ConnectAccountSheet: View {
    @State private var selectedAirline = "ua"
    @State private var username = ""
    @State private var password = ""
    @State private var ffNumber = ""
    @State private var isConnecting = false
    @Environment(\.dismiss) var dismiss
    
    var body: some View {
        NavigationStack {
            Form {
                Picker("Airline", selection: $selectedAirline) {
                    Text("United Airlines").tag("ua")
                    Text("American Airlines").tag("aa")
                    Text("Delta Air Lines").tag("dl")
                    Text("Southwest").tag("wn")
                }
                
                TextField("Username / Email", text: $username)
                    .textInputAutocapitalization(.none)
                SecureField("Password", text: $password)
                TextField("Frequent Flyer Number (Optional)", text: $ffNumber)
                
                Button(action: connect) {
                    if isConnecting {
                        ProgressView().frame(maxWidth: .infinity)
                    } else {
                        Text("Verify & Connect")
                            .frame(maxWidth: .infinity)
                            .bold()
                    }
                }
                .foregroundColor(.white)
                .listRowBackground(Color.blue)
            }
            .navigationTitle("Connect Airline")
            .toolbar {
                ToolbarItem(placement: .cancellationAction) {
                    Button("Cancel") { dismiss() }
                }
            }
        }
    }
    
    private func connect() {
        isConnecting = true
        // Scrapes/verifies credential on backend via API Gateway
        DispatchQueue.main.asyncAfter(deadline: .now() + 2) {
            isConnecting = false
            dismiss()
        }
    }
}

#Preview {
    ProfileView()
}
