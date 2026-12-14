package main;

use strict;
use warnings;

use Carp       qw(croak);
use File::Find ();
use File::Spec;
use FindBin qw($Bin);
use Test2::V0;

use lib "$Bin/../lib";

my $root = File::Spec->catdir( $Bin, File::Spec->updir );

# Files that a build writes into perl/ and that MANIFEST must not list.
my %generated = map { $_ => 1 }
    qw(Makefile Makefile.old pm_to_blib MYMETA.json MYMETA.yml META.json META.yml);

sub read_lines {
    my ($path) = @_;
    open my $fh, '<', $path or croak "cannot open $path: $!";
    my @lines = <$fh>;
    close $fh or croak "cannot close $path: $!";
    chomp @lines;
    return @lines;
}

sub dist_files {
    my @found;
    my $wanted = sub {
        return if -d $File::Find::name;
        my $path = File::Spec->abs2rel( $File::Find::name, $root );
        my $rel  = join q{/}, File::Spec->splitdir($path);
        return if $rel =~ m{\A(?:blib|[.]git)/}x || $generated{$rel};
        push @found, $rel;
        return;
    };
    File::Find::find( { wanted => $wanted, no_chdir => 1 }, $root );
    my @sorted = sort @found;
    return @sorted;
}

sub manifest_entries {
    my @entries;
    for my $line ( read_lines( File::Spec->catfile( $root, 'MANIFEST' ) ) ) {
        next if $line =~ m{\A\s*(?:\#|\z)}x;
        my ($name) = split m{\s+}x, $line;
        push @entries, $name;
    }
    return @entries;
}

my @on_disk = dist_files();
my @listed  = manifest_entries();
my %listed  = map { $_ => 1 } @listed;

is( [ grep { !$listed{$_} } @on_disk ], [], 'every file of perl/ is in MANIFEST' );
is( [ grep { !-e File::Spec->catfile( $root, $_ ) } @listed ], [], 'every MANIFEST line exists' );

my $loaded = eval { require Math::RiceMath::Unitary; 1 };
ok( $loaded, 'the module loads' ) or diag($@);

SKIP: {
    my $cargo = File::Spec->catfile( $root, File::Spec->updir, 'Cargo.toml' );
    skip 'Cargo.toml is not next to the dist', 1 if !-f $cargo;
    my ($version) = map { m{\Aversion\s*=\s*"([^"]+)"}x ? $1 : () } read_lines($cargo);
    is( $Math::RiceMath::Unitary::VERSION =~ s{\Av}{}rx,
        $version, '$VERSION equals the version of Cargo.toml' );
}

# Repo-only checks of the CPAN publish workflow. The file is not part of the dist.
SKIP: {
    my $wf = File::Spec->catfile( $root, File::Spec->updir, '.github', 'workflows', 'cpan.yml' );
    skip 'the CPAN workflow is not next to the dist', 6 if !-f $wf;
    my $text = join "\n", read_lines($wf);
    my $tag_patterns = qr{^\s{4}tags:\s*\['v\*',\s*'perl-v\*'\]}m;
    ok( $text =~ $tag_patterns, 'the workflow triggers on v* and perl-v* tags' );
    ok( $text =~ m{^\s{2}workflow_dispatch:}xm, 'the workflow has a workflow_dispatch trigger' );
    ok( $text =~ m{environment:\s*cpan\b}, 'the publish job uses environment cpan' );
    ok( $text =~ m{fastapi[.]metacpan[.]org/v1/release/Math-RiceMath-Unitary-}, 'the workflow checks MetaCPAN for duplicates' );
    ok( $text =~ m{cargo\s+build\s+--locked\s+--release\s+-p\s+ricemath-unitary-capi}, 'the workflow builds ricemath-unitary-capi' );
    my ($publish) = $text =~ m{^  publish:.*?(?=^  [A-Za-z_-]+:|\z)}ms;
    my $tag_push = qr{github[.]event_name\s*==\s*'push'\s*&&\s*\(startsWith\(github[.]ref,\s*'refs/tags/v'\)\s*\|\|\s*startsWith\(github[.]ref,\s*'refs/tags/perl-v'\)\)};
    my $upload = qr{cpan-upload\s+-u\s+"\$PAUSE_USER"};
    ok( defined $publish && $publish =~ $tag_push && $publish =~ $upload,
        'cpan-upload runs only in the publish job, gated on tag pushes' );
}

done_testing;

1;
