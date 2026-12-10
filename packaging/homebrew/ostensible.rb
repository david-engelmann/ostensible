class Ostensible < Formula
  desc "Mutate code under test and scan mock tautologies to convict tests that cannot fail"
  homepage "https://david-engelmann.github.io/ostensible/"
  version "0.26.0"
  license "MIT"

  on_macos do
    on_arm do
      url "https://github.com/david-engelmann/ostensible/releases/download/v0.26.0/ostensible-v0.26.0-aarch64-apple-darwin.tar.gz"
      sha256 "83ff40ba5754e83ea4260ce4cbaf8c23757ef4eedbce4e0ccb7342f0161cb85e"
    end

    on_intel do
      url "https://github.com/david-engelmann/ostensible/releases/download/v0.26.0/ostensible-v0.26.0-x86_64-apple-darwin.tar.gz"
      sha256 "0122debdef701a5f5030cf48d37ed2dfb98285a634cc943e8934ef4e7e2b510e"
    end
  end

  on_linux do
    on_arm do
      url "https://github.com/david-engelmann/ostensible/releases/download/v0.26.0/ostensible-v0.26.0-aarch64-unknown-linux-musl.tar.gz"
      sha256 "339332614d0aa33c02e9f9567b3da9e1aa33158bbddd48bdc6022ed87cf99881"
    end

    on_intel do
      url "https://github.com/david-engelmann/ostensible/releases/download/v0.26.0/ostensible-v0.26.0-x86_64-unknown-linux-musl.tar.gz"
      sha256 "fad5aef59cb260fe663efbe928f89210770b29c11bf55c33739d1a272911b183"
    end
  end

  def install
    bin.install "ostensible"
  end

  test do
    assert_match "ostensible #{version}", shell_output("#{bin}/ostensible --version")
  end
end
