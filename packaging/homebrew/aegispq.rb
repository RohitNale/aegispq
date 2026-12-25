# Generated from AegisPQ v0.1.0 release metadata. Do not edit by hand.
cask "aegispq" do
  arch arm: "aarch64", intel: "x86_64"

  version "0.1.0"
  sha256 arm:   "cd663f6ccf02df44fb18fca3b5cb471cf925322dd97b8408bc9c480524c7aa48",
         intel: "99a01463ba3b35a275294d6e4d9e82f49e4ba24491cc7d1f786c66254c997699"

  url "https://github.com/RohitNale/aegispq/releases/download/v#{version}/aegispq-#{version}-#{arch}-apple-darwin.tar.gz"

  name "AegisPQ"
  desc "Post-quantum SSH key audit, generation, host manager, and encrypted secret vault."
  homepage "https://github.com/RohitNale/aegispq"

  livecheck do
    url "https://github.com/RohitNale/aegispq/releases/latest"
    strategy :github_latest
  end

  app "AegisPQ.app"

  caveats <<~EOS
    AegisPQ is not currently code-signed or notarized with an Apple Developer ID.
    macOS Gatekeeper may block the first launch. To open it, use Finder's
    right-click > Open, or System Settings > Privacy & Security > Open Anyway.
    Do not disable Gatekeeper globally. Verify downloads with SHA256SUMS.txt.
  EOS
end
