import SwiftUI

struct PaywallView: View {
    @EnvironmentObject var storeManager: StoreManager
    @Environment(\.dismiss) var dismiss
    
    var body: some View {
        VStack(spacing: 24) {
            Text("Upgrade to Soar Pro")
                .font(.largeTitle)
                .bold()
                .padding(.top)
            
            Text("Unlock first-party AI agent bookings, automated check-ins, and price drop monitoring.")
                .font(.subheadline)
                .foregroundColor(.gray)
                .multilineTextAlignment(.center)
                .padding(.horizontal)
            
            VStack(alignment: .leading, spacing: 16) {
                FeatureRow(icon: "airplane.circle.fill", color: .blue, title: "Connect Unlimited Airlines", description: "Link AA, United, Delta & Southwest directly.")
                FeatureRow(icon: "sparkles", color: .purple, title: "1-Tap AI Agent Booking", description: "Agents book directly on airline sites using your miles & status.")
                FeatureRow(icon: "checkmark.circle.fill", color: .green, title: "Automated 24h Check-in", description: "Agents check you in and deliver your boarding pass to Apple Wallet.")
                FeatureRow(icon: "chart.line.downtrend.xyaxis.circle.fill", color: .orange, title: "Price Monitor & Auto-Refund", description: "Checks fares daily and claims credits if price drops.")
            }
            .padding()
            
            Spacer()
            
            Button(action: purchase) {
                Text("Start 7-Day Free Trial")
                    .frame(maxWidth: .infinity)
                    .bold()
                    .padding()
                    .background(Color.blue)
                    .foregroundColor(.white)
                    .cornerRadius(12)
            }
            .padding(.horizontal)
            
            Text("Then $19.99/month. Cancel anytime.")
                .font(.caption)
                .foregroundColor(.gray)
            
            Button("Restore Purchases") {
                // Trigger restore flow in RevenueCat
            }
            .font(.footnote)
            .foregroundColor(.blue)
        }
        .padding()
    }
    
    private func purchase() {
        Task {
            let success = await storeManager.purchasePro()
            if success {
                dismiss()
            }
        }
    }
}

struct FeatureRow: View {
    let icon: String
    let color: Color
    let title: String
    let description: String
    
    var body: some View {
        HStack(alignment: .top, spacing: 12) {
            Image(systemName: icon)
                .foregroundColor(color)
                .font(.title2)
            
            VStack(alignment: .leading, spacing: 4) {
                Text(title)
                    .font(.headline)
                Text(description)
                    .font(.subheadline)
                    .foregroundColor(.gray)
            }
        }
    }
}

#Preview {
    PaywallView()
        .environmentObject(StoreManager.shared)
}
