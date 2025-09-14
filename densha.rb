class Densha < Formula
  desc "Next.js-like web application framework built with Kotoba"
  homepage "https://github.com/jun784/densha"
  license "MIT"
  head "https://github.com/jun784/densha.git", branch: "main"

  depends_on "rust" => :build

  def install
    system "cargo", "install", *std_cargo_args
  end

  test do
    assert_match "densha", shell_output("#{bin}/densha --version")
  end
end
